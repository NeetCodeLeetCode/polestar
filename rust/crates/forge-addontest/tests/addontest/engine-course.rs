//! The Course (addon/HopHopQuest/Core/Course/Course.lua) at the Engine's writers: the step reorder moves the step on
//! screen through Own.move, so the Course logs each move and, with fork.courseClaims on (the default), refuses a
//! planner while another holds the arrow. With no other planner holding it nothing about the walk changes:
//! engine-live-order.rs holds the walks. Real Core manifest, stub world, a simulated player that follows only the arrow.
//!
//! Elwynn here is 3000 yd across (30 yd per map percent on x) and 2000 yd high (20 yd per percent on y).

use forge_addontest::{emitted, Addon, RunAddon, TEST_PACK, TEST_SOURCE};
use serde_json::{json, Value};

const WORLD: &str = r#"
local w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.level = 5
w.zone, w.subzone = "Elwynn Forest", ""
w.moveTo(1429, 47.6, 45.1)
w.onQuest(33, { 8 }, "Wolves Across the Border")
w.onQuest(7, { { required = 10, fulfilled = 8 } }, "Kobold Camp Cleanup")
w.onQuest(60, { { required = 5, fulfilled = 1 } }, "Candles")
"#;

// QUEST maps a step's "step:goal" to the quest whose work is done there.
const HELPERS: &str = r#"
E = HopHopQuest.Engine
w = stub.world
function flush() stub.advance(0.6) end
function at(x, y) w.moveTo(1429, x, y); stub.advance(1.2) end
-- The step on screen, and the one the guide is live on.
function shown() return E.GetStepIndex() end
-- Walk to what the arrow leads to, 3.5 yd every 0.5 s (7 yd/s); at its place the quest's work is done.
function follow(limit)
	local secs, yards, seen, last = 0, 0, {}, nil
	while secs < limit do
		local x = E.GetWaypoint()
		if not x then break end
		local key = x.stepIndex .. ":" .. x.goalIndex
		if key ~= last and QUEST[key] then seen[#seen + 1] = key end
		last = key
		local dx, dy = (x.x - w.x) * 30, (x.y - w.y) * 20
		local d = math.sqrt(dx * dx + dy * dy)
		if d <= 5 then
			-- A hand-in (TURNIN) is handed in there; other work is done.
			if QUEST[key] then (TURNIN and TURNIN[key] and w.turnIn or w.finish)(QUEST[key]) end
			stub.advance(0.6)
			secs = secs + 0.6
		else
			local step = math.min(d, 3.5)
			w.moveTo(1429, w.x + dx / d * step / 30, w.y + dy / d * step / 20)
			stub.advance(0.5)
			yards, secs = yards + step, secs + 0.5
		end
	end
	return { table.concat(seen, " "), math.floor(yards / 10 + 0.5) * 10 }
end
"#;

fn kill(title: &str, quest: u32, npc: u32, x: f64, y: f64) -> String {
	format!(r#"{{ title = "{title}", goals = {{ {{ t = "kill", target = "{title}", npc = {npc}, count = 8, quest = {quest}, oi = 1, map = 1429, x = {x}, y = {y} }} }} }},"#)
}

fn guide(steps: &str, quests: &str) -> String {
	format!(
		r#"
HopHopQuest.RegisterGuide({{ id = "test/order", pack = "test", title = "Order", minLevel = 1, maxLevel = 10, steps = {{ {steps} }} }})
QUEST = {{ {quests} }}
"#
	)
}

fn run(fork: &str, guide: &str, setup: &str, script: &str) -> Vec<Value> {
	let saved = format!(r#"HopHopQuestCharDB = {{ schema = 1, guide = "test/order" }}; HopHopQuestDB = {{ schema = 1, settings = {{ fork = {{ {fork} }} }} }}"#);
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: WORLD.into(),
		addons: vec![Addon::files("HopHopQuest", &["Core/Core.xml"])],
		saved: vec![("HopHopQuest".into(), saved)],
		script: [TEST_PACK, TEST_SOURCE, guide, HELPERS, "stub.login()", r#"stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)"#, setup, script].join("\n"),
		..Default::default()
	})
}

const ON: &str = r#"HopHopQuest.Set("behavior.stepReorder", true); flush()"#;

// The wolves 800 yd south of the player, then the vermin 500 yd south on the way: the guide walks past them.
fn way_back() -> String {
	guide(&format!("{}{}", kill("Wolves", 33, 299, 47.6, 85.0), kill("Vermin", 7, 6, 47.6, 70.0)), r#"["1:1"] = 33, ["2:1"] = 7"#)
}

// The Course's moves as `who what result arg` lines (the decisions that moved nothing are left out).
const LOG: &str = r#"
function moves()
	local out = {}
	for _, e in ipairs(HopHopQuest.Course.Log()) do
		if e.what then out[#out + 1] = table.concat({ e.who, e.what, e.result, e.arg or "nil" }, " ") end
	end
	return out
end"#;

#[test]
fn the_reorder_moves_the_step_through_the_course_and_the_log_says_so() {
	let out = run("", &way_back(), &format!("{LOG}\n{ON}"), r#"emit(shown()); emit(moves())"#);
	assert_eq!(out, vec![json!(2), json!(["reorder view done 2"])]);
}

#[test]
fn a_walk_with_the_claims_on_and_no_other_planner_is_the_same_walk() {
	let out = run("", &way_back(), &format!("{LOG}\n{ON}"), r#"emit(shown()); emit(follow(300))"#);
	assert_eq!(out, vec![json!(2), json!(["2:1 1:1", 790])]);
}

#[test]
fn with_the_claims_on_the_reorder_does_not_take_the_arrow_from_another_planner() {
	// The objective arrow holds the arrow (a claim that stays up while its move holds): the reorder is refused.
	let hold = r#"HopHopQuest.Course.Move("aim", "aim", { quest = 7 }, "took a line", function() end, function() return true end)"#;
	// It asks the Course first (Course.Blocker), so it is not refused at every poll: it waits and says why.
	let out = run("", &way_back(), &format!("{LOG}\n{hold}\n{ON}"), r#"emit(shown()); emit(moves()); emit(HopHopQuest.Course.Last("reorder").why)"#);
	assert_eq!(out, vec![json!(1), json!(["aim aim done quest 7"]), json!("the aim planner holds the arrow")]);
}

#[test]
fn with_the_claims_off_the_reorder_takes_the_step_whoever_held_the_arrow() {
	let hold = r#"HopHopQuest.Course.Move("aim", "aim", { quest = 7 }, "took a line", function() end, function() return true end)"#;
	let out = run("courseClaims = false", &way_back(), &format!("{LOG}\n{hold}\n{ON}"), r#"emit(shown()); emit(moves())"#);
	assert_eq!(out, vec![json!(2), json!(["aim aim done quest 7", "reorder view done 2"])]);
}

#[test]
fn the_step_goes_back_to_the_live_one_through_the_course_too() {
	// Walking far from the step shown hands it back: the release goes through the door as well.
	let out = run("", &way_back(), &format!("{LOG}\n{ON}"), r#"at(47.6, 5); at(47.6, 5); emit(moves())"#);
	let moves = out[0].as_array().unwrap();
	assert_eq!(moves[0], json!("reorder view done 2"), "{out:?}");
	assert!(moves.iter().any(|m| m.as_str().unwrap().starts_with("reorder view released")), "{out:?}");
}

// The log holds what the reorder weighed: each step of the window with its place in the best order, the walking of
// the best order against the guide's own, and what it wrote. A poll that moves nothing is logged as kept.
#[test]
fn the_reorder_logs_what_it_weighed_and_why_it_kept_the_step() {
	let script = r#"
		local took
		for _, e in ipairs(HopHopQuest.Course.Log()) do
			if e.result == "done" then took = took or e end
		end
		at(47.6, 44); at(47.6, 43)
		local kept = HopHopQuest.Course.Last("reorder")
		emit({ result = took.result, wrote = took.wrote, offers = took.offers, saved = took.score.saved > 0, own = took.score.own > took.score.best, kept = kept.result, keptWhy = kept.why, keptOffers = #kept.offers })"#;
	let out = run("", &way_back(), &format!("{LOG}\n{ON}"), script);
	let o = &out[0];
	assert_eq!(o["result"], "done");
	assert_eq!(o["wrote"]["step"], 2);
	assert_eq!(o["offers"][0]["id"], "s:1");
	assert_eq!(o["offers"][0]["verdict"], "later");
	assert_eq!(o["offers"][1]["id"], "s:2");
	assert_eq!(o["offers"][1]["verdict"], "first");
	assert_eq!(o["offers"][1]["rank"], 1);
	assert_eq!(o["saved"], true);
	assert_eq!(o["own"], true);
	assert_eq!(o["kept"], "kept");
	assert_eq!(o["keptOffers"], 2);
}

// The arrow that takes objectives logs the lines it scored, the best one's score and what it took.
#[test]
fn the_arrow_that_takes_a_line_logs_the_lines_it_scored() {
	let script = r#"
		HopHopQuest.Set("behavior.whileHereAim", true); stub.advance(3)
		at(47.6, 45.1); at(47.6, 45.1)
		local took
		for _, e in ipairs(HopHopQuest.Course.Log()) do
			if e.who == "aim" and e.result == "done" then took = took or e end
		end
		emit(took or HopHopQuest.Course.Log())"#;
	let near = guide(&format!("{}{}", kill("Wolves", 33, 299, 47.6, 85.0), kill("Vermin", 7, 6, 47.6, 43.0)), r#"["1:1"] = 33, ["2:1"] = 7"#);
	let out = run("", &near, "", script);
	let e = &out[0];
	assert_eq!(e["what"], "aim", "{out:?}");
	assert_eq!(e["wrote"]["quest"], 7, "{out:?}");
	assert_eq!(e["offers"][0]["id"], "q:7:work", "{out:?}");
	assert_eq!(e["offers"][0]["verdict"], "won", "{out:?}");
	assert!(e["offers"][0]["score"].as_f64().unwrap() > 0.0, "{out:?}");
	assert!(e["score"]["best"].as_f64().unwrap() > 0.0, "{out:?}");
}

// A line the arrow took ends under it (its work is done): the arrow goes back to the guide through the Course, as
// every other release does, so the log names the move and its reason (Own.hereLetGo).
#[test]
fn a_line_the_arrow_took_that_ends_under_it_is_released_through_the_course() {
	let script = r#"
		HopHopQuest.Set("behavior.whileHereAim", true); stub.advance(3)
		at(47.6, 45.1); at(47.6, 45.1)
		local took = false
		for _, e in ipairs(HopHopQuest.Course.Log()) do
			if e.who == "aim" and e.result == "done" then took = true end
		end
		w.finish(7); stub.fire("QUEST_LOG_UPDATE"); stub.advance(3)
		local out = {}
		for _, e in ipairs(HopHopQuest.Course.Log()) do
			if e.who == "aim" and e.result == "released" then out[#out + 1] = e.why end
		end
		emit(took); emit(out)"#;
	let near = guide(&format!("{}{}", kill("Wolves", 33, 299, 47.6, 85.0), kill("Vermin", 7, 6, 47.6, 43.0)), r#"["1:1"] = 33, ["2:1"] = 7"#);
	let out = run("", &near, "", script);
	assert_eq!(out[0], json!(true), "the arrow did not take the line: {out:?}");
	assert_eq!(out[1], json!(["went back to the guide: the line went"]), "{out:?}");
}

// From a real report: the arrow took a line, the player walked away from it, and 30 s later (the arrow's own rest)
// it took the same line again, four times in seven minutes. The walk-away now rests the line in the Course, for every
// planner, until the live step changes. With the claims switch off the old 30 s rest is all there is.
const WALK_AWAY: &str = r#"
	HopHopQuest.Set("behavior.whileHereAim", true); stub.advance(3)
	at(47.6, 45.1); at(47.6, 45.1)
	local function takes()
		local n = 0
		for _, e in ipairs(HopHopQuest.Course.Log()) do
			if e.who == "aim" and e.result == "done" then n = n + 1 end
		end
		return n
	end
	local first = takes()
	-- Far from the line: it is handed back and rests.
	at(47.6, 49); at(47.6, 49); at(47.6, 49)
	local rested = HopHopQuest.Course.Rested("q:7:work")
	-- Back beside the line, a minute on (the arrow's own rest is 30 s).
	at(47.6, 45.1); stub.advance(60); at(47.6, 45.1); at(47.6, 45.1)
	local why = {}
	for _, e in ipairs(HopHopQuest.Course.Log()) do why[#why + 1] = e.who .. " " .. tostring(e.result) .. " " .. tostring(e.why) end
	emit({ first = first, rested = rested, again = takes(), why = why })"#;

#[test]
fn a_line_the_player_walked_away_from_stays_rested_past_the_arrows_own_rest() {
	let near = guide(&format!("{}{}", kill("Wolves", 33, 299, 47.6, 85.0), kill("Vermin", 7, 6, 47.6, 43.0)), r#"["1:1"] = 33, ["2:1"] = 7"#);
	let out = run("", &near, "", WALK_AWAY);
	assert_eq!((&out[0]["first"], &out[0]["rested"], &out[0]["again"]), (&json!(1), &json!(true), &json!(1)), "{out:?}");
	let old = run("courseClaims = false", &near, "", WALK_AWAY);
	assert_eq!(old[0]["first"], 1, "{old:?}");
	assert_eq!(old[0]["again"], 2, "with the claims off the line comes back after 30 s: {old:?}");
}

// The invariant of the Course: the arrow leads to a goal of the step on screen, at every poll of a walk. A planner
// that moves the step (the reorder) moves it with the arrow, so the text and the arrow cannot name two places.
#[test]
fn the_arrow_leads_in_the_step_on_screen_at_every_poll_of_the_walk() {
	let script = r#"
		local disagree, polls = 0, 0
		for _ = 1, 600 do
			local x = E.GetWaypoint()
			if not x then break end
			polls = polls + 1
			if x.stepIndex ~= E.GetStepIndex() then disagree = disagree + 1 end
			local dx, dy = (x.x - w.x) * 30, (x.y - w.y) * 20
			local d = math.sqrt(dx * dx + dy * dy)
			if d <= 5 then
				local key = x.stepIndex .. ":" .. x.goalIndex
				if QUEST[key] then w.finish(QUEST[key]) end
				stub.advance(0.6)
			else
				local step = math.min(d, 3.5)
				w.moveTo(1429, w.x + dx / d * step / 30, w.y + dy / d * step / 20)
				stub.advance(0.5)
			end
		end
		emit({ disagree = disagree, walked = polls > 100 })"#;
	let out = run("", &way_back(), ON, script);
	assert_eq!(out, vec![json!({ "disagree": 0, "walked": true })]);
}

/// Parity probe for fork.courseClaims: every character, the guide's order and Fastest XP, claims on (the default) against off.
/// SCENARIO_FAMILY=calm|life|levels|toggle|chaos, SCENARIO_SEEDS=1-3, SCENARIO_ONLY=<part of a name>, SCENARIO_SECONDS.
#[test]
#[ignore = "probe"]
fn probe_claims_parity() {
	use super::engine_scenarios::{play, seeded, CHARS, FASTEST};
	let family = std::env::var("SCENARIO_FAMILY").unwrap_or_else(|_| "calm".into());
	let kinds: Vec<&str> = match family.as_str() {
		"calm" => vec![],
		"life" => vec!["die", "wander", "afk", "abandon"],
		"chaos" => vec!["die", "wander", "afk", "abandon", "level", "toggle", "recalibrate"],
		other => panic!("unknown family {other}"),
	};
	let (lo, hi) = {
		let v = std::env::var("SCENARIO_SEEDS").unwrap_or_else(|_| "1-1".into());
		let (a, b) = v.split_once('-').unwrap_or((&v, &v));
		(a.parse::<u64>().unwrap(), b.parse::<u64>().unwrap())
	};
	let secs: u32 = std::env::var("SCENARIO_SECONDS").ok().and_then(|v| v.parse().ok()).unwrap_or(3600);
	let only = std::env::var("SCENARIO_ONLY").unwrap_or_default();
	let n = |m: &Value, k: &str| m[k].as_f64().unwrap_or(0.0);
	for c in CHARS.iter().filter(|c| only.is_empty() || c.0.contains(&only)) {
		for seed in lo..=hi {
			for (arm, base) in [("D", seeded(c, seed, secs, &kinds)), ("F", seeded(c, seed, secs, &kinds).with(FASTEST))] {
				let on = play(&base);
				let off = play(&base.clone().with(&[("fork.courseClaims", "false")]));
				eprintln!(
					"{:<18} {family} seed {seed} {arm}: off {:>5.0}s lv{} {:>6.0} yd {} rev | on {:>5.0}s lv{} {:>6.0} yd {} rev | on/off time {:.3}",
					c.0,
					n(&off, "seconds"),
					n(&off, "level"),
					n(&off, "yards"),
					n(&off, "reversals"),
					n(&on, "seconds"),
					n(&on, "level"),
					n(&on, "yards"),
					n(&on, "reversals"),
					n(&on, "seconds") / n(&off, "seconds").max(1.0)
				);
			}
		}
	}
}

#[test]
fn the_standing_of_the_open_guide_reads_its_levels_against_the_character() {
	// Level 5 in a guide of levels 1 to 10: in range. At 10 the guide's top is reached: it still fits. At 11 it is
	// past, not yet outgrown, and the guide for the level is weighed against it. No level falls between Fits and Behind.
	let out = run(
		"",
		&way_back(),
		"",
		r#"
local S = HopHopQuest.Course.Standing
local a = S.Now()
w.level = 10; stub.fire("PLAYER_LEVEL_UP", 10); stub.advance(0.6)
local b = S.Now()
w.level = 11; stub.fire("PLAYER_LEVEL_UP", 11); stub.advance(0.6)
local c = S.Now()
emit({ a.guide, a.state, a.level, a.lo, a.top }); emit({ b.state, b.level }); emit({ c.state, c.level })
local both = {}
for _, st in ipairs({ "ahead", "in", "top", "past", "outgrown" }) do
	both[#both + 1] = (S.Fits(st) and "fits" or "") .. (S.Behind(st) and "behind" or "")
end
emit(both)"#,
	);
	assert_eq!(out, vec![json!(["test/order", "in", 5, 1, 10]), json!(["top", 10]), json!(["past", 11]), json!(["", "fits", "fits", "behind", "behind"])]);
}

// The one rule for "the player walked away" (Course/Reach.lua), which the arrow that takes objectives and the step
// reorder both use: away when more than DEVIATE (60) yd past the nearest approach, measured again when the places change.
#[test]
fn the_course_has_one_walk_away_rule_for_every_planner() {
	let out = run(
		"",
		&way_back(),
		"",
		r#"
		local R = HopHopQuest.Course.Reach
		local min, n, away = R.Away(nil, nil, 100, 1)
		emit({ min, n, away })
		-- Nearer: the nearest moves. Up to 60 yd past it is no walk away, more is.
		min, n, away = R.Away(min, n, 20, 1); emit({ min, away })
		min, n, away = R.Away(min, n, 80, 1); emit({ min, away })
		min, n, away = R.Away(min, n, 81, 1); emit({ min, away })
		-- Another count of places (a goal done): measured again from where the player stands.
		min, n, away = R.Away(min, n, 200, 2); emit({ min, n, away })
		emit(R.DEVIATE)"#,
	);
	assert_eq!(out, vec![json!([100, 1, false]), json!([20, false]), json!([20, false]), json!([20, true]), json!([200, 2, false]), json!(60)]);
}

// The reorder rests in the Course's store like the arrow does: after a walk away the module rests for REST_SECS
// ("time") and the step walked away from until the live step changes ("step"); Recalibrate forgets both.
#[test]
fn the_reorders_rests_are_the_courses_and_recalibrate_forgets_them() {
	let out = run(
		"",
		&way_back(),
		ON,
		r#"
		local function rests()
			local out = {}
			for _, r in ipairs(HopHopQuest.Course.Rests()) do out[#out + 1] = r.id .. " " .. r.scope end
			return out
		end
		emit(shown()); emit(rests())
		-- Far off to the east: more than 60 yd past the nearest the player got to the step shown.
		at(90.0, 10.0)
		emit(shown()); emit(rests())
		stub.advance(35)
		emit(rests())
		E.Recalibrate()
		emit(rests())"#,
	);
	assert_eq!(out, vec![json!(2), json!({}), json!(1), json!(["reorder:test/order:2 step", "reorder:test/order:cool time"]), json!(["reorder:test/order:2 step"]), json!({})]);
}

// Recalibrate forgets the old claims and rests before it chooses again, not after: the step it chooses in the same call
// keeps its claim, and a walk-away counted before the Recalibrate does not count again after it. Before, the Course
// cleared every claim when RECALIBRATED fired, after the polls had already chosen, so the new step was held by nobody.
#[test]
fn recalibrate_keeps_the_claim_of_the_step_it_chose_and_forgets_old_walk_aways() {
	let out = run(
		"",
		&way_back(),
		ON,
		r#"
		local C = HopHopQuest.Course
		emit(shown())
		C.Walked("q:99:work")
		E.Recalibrate()
		local h = C.Holder()
		-- A walk-away after the Recalibrate is the first one: a "step" rest, not the zone's.
		C.Walked("q:99:work")
		local _, scope = C.Rested("q:99:work")
		emit({ shown(), h and h.who or false, scope })"#,
	);
	assert_eq!(out, vec![json!(2), json!([2, "reorder", "step"])]);
}

// The reorder's claim asks whether its step is still shown. With the last tab closed there is no guide: the answer is no,
// and the claim goes. Before, the question indexed the reorder's states with a nil guide, a Lua error in the routing
// report within a minute of closing the last tab.
#[test]
fn the_reorders_claim_goes_with_the_last_tab_and_raises_no_error() {
	let out = run(
		"",
		&way_back(),
		ON,
		r#"
		local C = HopHopQuest.Course
		local before = C.Holder()
		E.CloseTab(1, true)
		local ok, h = pcall(C.Holder)
		local holder = false
		if not ok then holder = tostring(h) elseif h then holder = h.who end
		emit({ before and before.who or false, ok, holder })"#,
	);
	assert_eq!(out, vec![json!(["reorder", true, false])]);
}

// The vermin 500 yd south (the reorder shows them first), the wolves 800 yd south, a level wait that ends the reorder's
// window, three stops at the wolves (the arrow's planner looks no farther), then Maybell's hand-in for Candles at (x, y):
// a line of a later step, as the hand-ins in Thunder Bluff were in the routing report of 2026-12-02.
fn with_maybell(x: f64, y: f64) -> String {
	let wait = r#"{ title = "Wait", goals = { { t = "level", level = 6 } } },"#;
	let pad = r#"{ title = "Stay", goals = { { t = "goto", map = 1429, x = 47.6, y = 85, r = 10 } } },"#.repeat(3);
	let maybell =
		format!(r#"{{ title = "Maybell", goals = {{ {{ t = "turnin", quest = 60, title = "Candles", npc = 251, npcName = "Maybell Maclure", qlvl = 5, map = 1429, x = {x}, y = {y} }} }} }},"#);
	guide(&format!("{}{}{wait}{pad}{maybell}", kill("Wolves", 33, 299, 47.6, 85.0), kill("Vermin", 7, 6, 47.6, 70.0)), r#"["1:1"] = 33, ["2:1"] = 7, ["7:1"] = 60"#)
}

// The candles are found, then the reorder and the arrow that takes lines go on.
const BOTH: &str = r#"TURNIN = { ["7:1"] = true }; w.finish(60); stub.fire("QUEST_LOG_UPDATE"); flush()
HopHopQuest.Set("behavior.stepReorder", true); HopHopQuest.Set("behavior.whileHereAim", true); flush(); flush()"#;

// The Course's answers as `who result why` lines.
const WHY: &str = r#"
function why()
	local out = {}
	for _, e in ipairs(HopHopQuest.Course.Log()) do out[#out + 1] = e.who .. " " .. tostring(e.result) .. " " .. tostring(e.why) end
	return out
end"#;

#[test]
fn a_line_on_the_way_rides_on_the_step_the_reorder_shows_and_the_step_comes_back_after_it() {
	// Maybell 60 yd south, on the way to the vermin the reorder shows. Before, the Course refused the arrow's line at every
	// poll while the reorder held the step (twice a second in Thunder Bluff), and the player walked past her.
	let out = run(
		"",
		&with_maybell(48.6, 48.0),
		&format!("{LOG}\n{WHY}\n{BOTH}"),
		r#"
		local x = E.GetWaypoint()
		emit({ shown(), x.stepIndex .. ":" .. x.goalIndex })
		emit(follow(300))
		local refused = 0
		for _, m in ipairs(moves()) do if m:find(" refused ") then refused = refused + 1 end end
		emit(refused)"#,
	);
	assert_eq!(out[0], json!([2, "7:1"]), "the step stays shown and the arrow leads to the line: {out:?}");
	assert_eq!(out[1][0], json!("7:1 2:1 1:1"), "{out:?}");
	assert_eq!(out[2], json!(0), "{out:?}");
}

#[test]
fn a_line_taken_in_the_poll_the_reorder_moves_the_step_is_held_for_the_step_shown_then() {
	// Maybell's line is shown with both planners off. Both go on, and in one poll the reorder shows the vermin and the
	// arrow takes the line. Before, the line was taken for the step on screen before that poll and let go at the next one
	// as "its step or the continent changed", and the arrow took another line: in Thunder Bluff (2026-12-02) the reorder
	// handed its step back in the poll the arrow took the hand-in, and the arrow went to two other lines before it.
	let out = run(
		"",
		&with_maybell(48.6, 48.0),
		&format!("{LOG}\n{WHY}"),
		r#"
		TURNIN = { ["7:1"] = true }; w.finish(60); stub.fire("QUEST_LOG_UPDATE"); flush(); flush()
		HopHopQuest.Set("behavior.stepReorder", true); HopHopQuest.Set("behavior.whileHereAim", true)
		local c, px, py = HopHopQuest.Compat.GetPlayerWorldPosition()
		E.WhileHereTick(c, px, py)
		flush(); flush(); flush()
		local x = E.GetWaypoint()
		emit({ shown(), x.stepIndex .. ":" .. x.goalIndex })
		local let = {}
		for _, l in ipairs(why()) do if l:find("^aim released") then let[#let + 1] = l end end
		emit(table.concat(let, " | "))"#,
	);
	assert_eq!(out[0], json!([2, "7:1"]), "the reorder shows the vermin and the arrow holds the line: {out:?}");
	assert_eq!(out[1], json!(""), "{out:?}");
}

// The routing report of 2026-12-04 (build 2047212ac): the step went 48 to 53 to 59 to 48 in one second and the arrow
// followed each. The reorder put step 53 on screen; the next evaluation found it done and followed it forward, as it
// does a step the player looked at, to 59 (a step the reorder never chose); the next poll handed 59 back. A step the
// reorder shows goes back to the live step in the same evaluation. The vermin (step 2) is shown; its work is done.
#[test]
fn a_step_the_reorder_shows_goes_back_to_the_live_step_when_it_is_done_not_forward() {
	let g = guide(&format!("{}{}{}", kill("Wolves", 33, 299, 47.6, 85.0), kill("Vermin", 7, 6, 47.6, 70.0), kill("Boars", 60, 77, 47.6, 72.0)), r#"["1:1"] = 33, ["2:1"] = 7, ["3:1"] = 60"#);
	let out = run("", &g, &format!("{LOG}\n{ON}"), r#"emit(shown()); w.finish(7); stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.3); emit(shown()); emit(HopHopQuest.Course.Last("reorder").why)"#);
	assert_eq!(out, vec![json!(2), json!(1), json!("went back to the live step: the step shown was done")], "{out:?}");
}

// A step the player looked at (Next) still follows forward when it is done: it is theirs, not the reorder's.
#[test]
fn a_step_the_player_looked_at_still_follows_forward_when_it_is_done() {
	let g = guide(&format!("{}{}{}", kill("Wolves", 33, 299, 47.6, 85.0), kill("Vermin", 7, 6, 47.6, 70.0), kill("Boars", 60, 77, 47.6, 72.0)), r#"["1:1"] = 33, ["2:1"] = 7, ["3:1"] = 60"#);
	let out = run("", &g, "", r#"E.Next(); flush(); emit(shown()); w.finish(7); stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.3); emit(shown())"#);
	assert_eq!(out, vec![json!(2), json!(3)], "{out:?}");
}
