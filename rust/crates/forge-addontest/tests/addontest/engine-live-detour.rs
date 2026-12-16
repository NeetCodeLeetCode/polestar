//! behavior.whileHereAim (addon/HopHopQuest/Core/Engine.lua, Own.hereAutoAim): the arrow leads to a "While you're here"
//! objective by itself, as if the player had clicked the line, when the walk is worth it: its quest's XP for each
//! minute of extra walking off the way the guide leads, through the guide's next stops (Core/StopPlanner.lua scores
//! the orders of the lines shown). Off by default. The tests walk a simulated player that follows only the arrow, at
//! 7 yd/s, so the walked yards and the order of the arrow's stops are the measure. Real Core manifest, stub world.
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
w.onQuest(60, { { text = "Large Candle: 1/3", type = "item", required = 3, fulfilled = 1 } }, "Candles")
"#;

// The arrow's stops in order (the quest steps only), the yards walked and the seconds, for a player who only follows
// the arrow. QUEST (set by the guide) maps a step's "step:goal" to the quest whose work is done there.
const HELPERS: &str = r#"
E = HopHopQuest.Engine
w = stub.world
function flush() stub.advance(0.6) end
function at(x, y) w.moveTo(1429, x, y); stub.advance(1.2) end
function wp()
	local x = E.GetWaypoint()
	return x and (x.stepIndex .. ":" .. x.goalIndex) or "none"
end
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
			if QUEST[key] then w.finish(QUEST[key]) end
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

// Step 1: the wolves, 800 yd south of the player. Then `pad` goto steps at the wolves (the guide's next stops), then
// the vermin at (vx, vy). `extra`: more steps. With pad 3 the vermin are past the stops the planner looks through;
// with pad 0 the guide goes to them right after the wolves.
fn guide_with(pad: usize, wolves_extra: &str, vermin: &str, extra: &str) -> String {
	let steps = 2 + pad;
	let on = r#"{ title = "Stay", goals = { { t = "goto", map = 1429, x = 47.6, y = 85, r = 10 } } },"#.repeat(pad);
	format!(
		r#"
HopHopQuest.RegisterGuide({{
	id = "test/detour", pack = "test", title = "Detour", minLevel = 1, maxLevel = 10,
	steps = {{
		{{ title = "Wolves", goals = {{ {{ t = "kill", target = "Young Wolf", npc = 299, count = 8, quest = 33, oi = 1, map = 1429, x = 47.6, y = 85{wolves_extra} }} }} }},
		{on}
		{{ title = "Vermin", goals = {{ {{ t = "kill", target = "Kobold Vermin", npc = 6, count = 10, quest = 7, oi = 1, map = 1429, {vermin} }} }} }},
		{extra}
	}},
}})
QUEST = {{ ["1:1"] = 33, ["{steps}:1"] = 7, ["{next}:1"] = 60 }}
"#,
		next = steps + 1
	)
}

// The vermin at step 5, past the wolves' next stops: only what they are worth against the walking counts.
fn guide(wolves_extra: &str, vermin: &str, extra: &str) -> String {
	guide_with(3, wolves_extra, vermin, extra)
}

// The vermin at step 2: the guide goes to them right after the wolves, so doing them first saves the way back.
fn near(wolves_extra: &str, vermin: &str, extra: &str) -> String {
	guide_with(0, wolves_extra, vermin, extra)
}

// The vermin step and the extra step of `guide`.
const V: &str = "5:1";
const X: &str = "6:1";

// The vermin 500 yd south of the player, on the way to the wolves.
const ON_THE_WAY: &str = "x = 47.6, y = 70";
// The vermin 150 yd east of the way: a detour of about 33 s at its nearest, 20 s when it first shows.
const OFF_THE_WAY: &str = "x = 52.6, y = 70";

fn run(guide: &str, setup: &str, script: &str) -> Vec<Value> {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: WORLD.into(),
		addons: vec![Addon::files("HopHopQuest", &["Core/Core.xml"])],
		saved: vec![("HopHopQuest".into(), r#"HopHopQuestCharDB = { schema = 1, guide = "test/detour" }"#.into())],
		script: [TEST_PACK, TEST_SOURCE, guide, HELPERS, "stub.login()", r#"stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)"#, setup, script].join("\n"),
		..Default::default()
	})
}

const ON: &str = r#"HopHopQuest.Set("behavior.whileHereAim", true); flush()"#;

#[test]
fn off_by_default_the_arrow_walks_the_guide_and_comes_back_for_the_vermin() {
	let out = run(&guide("", ON_THE_WAY, ""), "", r#"emit(HopHopQuest.Get("behavior.whileHereAim")); emit(follow(300))"#);
	// 800 yd south to the wolves, then 300 yd back north to the vermin passed on the way (each stop is reached
	// 5 yd short of its point).
	assert_eq!(out, vec![json!(false), json!(["1:1 5:1", 1090])]);
}

#[test]
fn an_objective_on_the_way_is_taken_and_the_walk_gets_shorter() {
	let out = run(&guide("", ON_THE_WAY, ""), ON, r#"emit(follow(300))"#);
	// The vermin first (500 yd), then the wolves (300 yd): 790 yd, not 1090.
	assert_eq!(out, vec![json!(["1:1 5:1 1:1", 790])]);
}

// One reading of a fight for every planner (the routing review of 2026-12-02, finding 9). The client's combat lockdown can
// hold while the player is no longer "affecting combat"; the cards and the trips read the lockdown, the arrow's poll read
// the other call, so the arrow moved while a card and a trip waited. The arrow takes nothing while either holds.
#[test]
fn the_arrow_takes_no_line_while_the_combat_lockdown_holds() {
	let out = run(
		&guide("", ON_THE_WAY, ""),
		ON,
		r#"
		UnitAffectingCombat = function() return false end
		InCombatLockdown = function() return true end
		w.moveTo(1429, 47.6, 62); stub.advance(0.6)
		local seen = {}
		for _ = 1, 4 do stub.advance(0.6); seen[#seen + 1] = wp() end
		InCombatLockdown = function() return false end
		for _ = 1, 3 do stub.advance(0.6) end
		emit({ table.concat(seen, " "), wp() })"#,
	);
	assert_eq!(out, vec![json!(["1:1 1:1 1:1 1:1", "5:1"])]);
}

// The routing report of 2026-12-03 (Barrens): the arrow took a hand-in beside the player, the guide moved to its next step,
// and the arrow let the line go ("its step changed") and then waited for a cheaper path later. A line the arrow took stays
// through a step change; only a line done, gone, walked away from or skipped goes back to the guide.
#[test]
fn a_line_the_arrow_took_stays_when_the_guide_moves_to_its_next_step() {
	let out = run(
		&guide("", ON_THE_WAY, ""),
		ON,
		r#"
		w.moveTo(1429, 47.6, 62); stub.advance(0.6); stub.advance(0.6)
		local before = wp()
		w.finish(33)
		stub.fire("QUEST_LOG_UPDATE")
		local seen = {}
		for _ = 1, 5 do stub.advance(0.6); seen[#seen + 1] = wp() end
		emit({ before, table.concat(seen, " ") })"#,
	);
	assert_eq!(out, vec![json!(["5:1", "5:1 5:1 5:1 5:1 5:1"])]);
}

// The routing report of 2026-12-03 (Ashenvale): the arrow took a hand-in, the player hearthed or flew, the hand-in was done
// under a poll that waits, and the arrow fell back to the guide's goal while the report still said "an objective the arrow
// took by itself". The report names whose goal the arrow follows, not whose goal the planner holds.
#[test]
fn the_report_says_the_guide_when_the_arrow_follows_the_guide_while_the_planner_keeps_a_line() {
	let out = run(
		&guide("", ON_THE_WAY, ""),
		ON,
		r#"
		w.moveTo(1429, 47.6, 62); stub.advance(0.6); stub.advance(0.6)
		local before = HopHopQuest.Engine.RoutingState().arrowFrom
		w.finish(7)
		local out = { before }
		for _, dt in ipairs({ 0.05, 0.1, 0.2, 0.3 }) do
			stub.advance(dt)
			out[#out + 1] = HopHopQuest.Engine.RoutingState().arrowFrom .. "@" .. wp()
		end
		emit(out)"#,
	);
	assert_eq!(out, vec![json!(["auto", "guide@1:1", "guide@1:1", "guide@1:1", "guide@1:1"])]);
}

// The On the way list's answer (Own.hereWay): with Take nearby objectives off the arrow stays with the guide, and the
// line still says whether the route passes it, by the arrow's own planner.
const WAY: &str = r#"
for _ = 1, 4 do flush() end
local out = {}
for _, v in ipairs(E.GetWhileHereList(true)) do
	if v.quest == 7 then out[#out + 1] = { v.way or "none", v.waySecs and math.floor(v.waySecs + 0.5) or "none" } end
end
emit({ wp(), out })"#;

#[test]
fn with_the_setting_off_the_list_still_says_which_lines_are_on_the_way() {
	let on = run(&guide("", ON_THE_WAY, ""), "", &format!("at(47.6, 65)\n{WAY}"));
	assert_eq!(on, vec![json!(["1:1", [["now", 0]]])]);
	let off = run(&guide("", OFF_THE_WAY, ""), "", &format!("at(47.6, 68)\n{WAY}"));
	assert_eq!(off, vec![json!(["1:1", [["off", "none"]]])]);
}

// The One On the way list (Own.wayList): Autopilot off, a line off the route shows last and dimmed (wayOff) with how
// far it is there and back. With Autopilot's hands off the route leaves it, so the rows leave it too; the full list
// (the quest item button, the log) keeps it. A line on the way shows either way.
const ROWS: &str = r#"
for _ = 1, 4 do flush() end
local function q7(list)
	for i, v in ipairs(list) do
		if v.quest == 7 then return { i == #list, v.wayOff or false, v.waySub or "none" } end
	end
	return false
end
local plain = q7(E.GetWhileHereList())
HopHopQuest.FastestXP.On = function() return true end
HopHopQuest.Set("behavior.whileHereAim", true); flush(); flush()
emit({ plain, q7(E.GetWhileHereList()), q7(E.GetWhileHereList(true)) })"#;

#[test]
fn with_autopilot_on_the_list_leaves_out_a_line_off_the_route_and_off_it_dims_it_last() {
	let off = run(&guide("", OFF_THE_WAY, ""), "", &format!("at(47.6, 68)\n{ROWS}"));
	let far = json!([true, true, "Off the route \u{b7} about 55 s there and back"]);
	assert_eq!(off, vec![json!([far, false, far])]);
	let on = run(&guide("", ON_THE_WAY, ""), "", &format!("at(47.6, 65)\n{ROWS}"));
	let near = json!([true, false, "Right on your way"]);
	assert_eq!(on, vec![json!([near, near, near])], "a line on the way shows with Autopilot on or off");
}

#[test]
fn a_detour_over_the_seconds_limit_stays_with_the_guide_and_a_higher_limit_takes_it() {
	let g = guide("", OFF_THE_WAY, "");
	let out = run(&g, ON, r#"emit(follow(300))"#);
	assert_eq!(out[0][0], json!("1:1 5:1"), "15 s is under the detour");
	let out = run(&g, &format!("{ON}\nHopHopQuest.Set(\"behavior.whileHereAimSeconds\", 60); flush()"), r#"emit(follow(300))"#);
	assert_eq!(out[0][0], json!("1:1 5:1 1:1"), "60 s covers it");
}

#[test]
fn the_arrow_goes_back_to_the_guide_when_the_objective_is_done() {
	let out = run(
		&guide("", ON_THE_WAY, ""),
		ON,
		r#"
		at(47.6, 62); at(47.6, 62)
		emit(wp())
		w.finish(7); flush(); flush()
		emit(wp())"#,
	);
	assert_eq!(out, vec![json!("5:1"), json!("1:1")]);
}

#[test]
fn a_line_the_player_clicked_is_not_replaced() {
	// The vermin (on the way, 0 s) and the candles (90 yd east, about 8 s): the nearest detour would win by itself.
	let candles = r#"{ title = "Candles", goals = { { t = "collect", item = 772, itemName = "Large Candle", count = 3, quest = 60, oi = 1, map = 1429, x = 50.6, y = 68 } } }"#;
	let g = guide("", ON_THE_WAY, candles);
	let alone = run(&g, ON, r#"at(47.6, 62); at(47.6, 62); emit(wp())"#);
	assert_eq!(alone, vec![json!("5:1")]);
	let clicked = run(
		&g,
		"",
		r#"
		at(47.6, 62)
		for i, v in ipairs(E.GetWhileHereList()) do if v.step == 6 then E.AimWhileHere(i) end end
		flush()
		emit(wp())
		HopHopQuest.Set("behavior.whileHereAim", true); stub.advance(3)
		emit(wp())"#,
	);
	assert_eq!(clicked, vec![json!("6:1"), json!("6:1")]);
}

#[test]
fn a_dismissed_line_is_not_taken_again() {
	let out = run(
		&guide("", ON_THE_WAY, ""),
		ON,
		r#"
		at(47.6, 62); at(47.6, 62)
		emit(wp())
		E.DismissWhileHere(1); flush()
		emit(wp())
		stub.advance(10)
		emit(wp())"#,
	);
	assert_eq!(out, vec![json!("5:1"), json!("1:1"), json!("1:1")]);
}

#[test]
fn nothing_is_taken_in_combat_until_it_ends() {
	let out = run(
		&guide("", ON_THE_WAY, ""),
		ON,
		r#"
		stub.inCombat = true
		at(47.6, 62); at(47.6, 62)
		emit(wp())
		stub.inCombat = false
		stub.advance(2)
		emit(wp())"#,
	);
	assert_eq!(out, vec![json!("1:1"), json!("5:1")]);
}

#[test]
fn an_escort_on_the_live_step_holds_every_line() {
	let out = run(&guide(", escort = true", ON_THE_WAY, ""), ON, r#"at(47.6, 62); at(47.6, 62); stub.advance(2); emit(wp())"#);
	assert_eq!(out, vec![json!("1:1")]);
}

#[test]
fn mobs_above_the_players_level_are_not_taken_until_the_player_has_killed_there() {
	// The world's 8 of 10 vermin are kills already made: no level limit then (Own.hereReach). With none made, the limit holds.
	let fresh = run(&guide("", &format!("{ON_THE_WAY}, lvl = 9"), ""), ON, r#"w.progress(7, 1, 0); stub.fire("QUEST_LOG_UPDATE"); flush(); at(47.6, 62); at(47.6, 62); stub.advance(2); emit(wp())"#);
	assert_eq!(fresh, vec![json!("1:1")]);
	let begun = run(&guide("", &format!("{ON_THE_WAY}, lvl = 9"), ""), ON, r#"at(47.6, 62); at(47.6, 62); stub.advance(2); emit(wp())"#);
	assert_eq!(begun, vec![json!("5:1")]);
}

// A hand-in or a pick-up line on the way takes the arrow: it joins the objective lines in one path search, worth the
// seconds its own line allows (Own.hereStopValue). The talk saves the walk back to that NPC. The wolves are 460 yd
// south of the player; step 6 is the NPC's.
fn stop_at(x: &str, goal: &str, script: &str) -> Vec<Value> {
	let step = format!(r#"{{ title = "Maybell", goals = {{ {{ {goal}, npc = 251, npcName = "Maybell Maclure", qlvl = 5, map = 1429, x = {x}, y = 70 }} }} }}"#);
	run(&guide("", "x = 47.6, y = 20", &step), ON, &format!("{script}\nat(47.6, 62); at(47.6, 62); stub.advance(2); emit(wp())"))
}

#[test]
fn a_pick_up_on_the_way_is_taken_and_one_far_off_the_way_is_not() {
	let take = r#"t = "accept", quest = 106, title = "Young Lovers""#;
	// 160 yd south, on the way to the wolves: no walk out of the way.
	assert_eq!(stop_at("47.6", take, ""), vec![json!("6:1")]);
	// 370 yd east: about 75 s out of the way, over the line's 20 s.
	assert_eq!(stop_at("60", take, ""), vec![json!("1:1")]);
}

#[test]
fn a_hand_in_on_the_way_is_taken_and_the_arrow_goes_back_to_the_guide_once_it_is_done() {
	let hand = r#"t = "turnin", quest = 60, title = "Candles""#;
	assert_eq!(stop_at("47.6", hand, "w.finish(60); stub.fire(\"QUEST_LOG_UPDATE\"); flush()"), vec![json!("6:1")]);
	// Handed in there, the line goes and the arrow leads to the wolves again.
	let out = stop_at("47.6", hand, "w.finish(60); stub.fire(\"QUEST_LOG_UPDATE\"); flush()\nat(47.6, 62); at(47.6, 62); stub.advance(2)\nat(47.6, 70); w.turnIn(60); stub.advance(2)");
	assert_eq!(out, vec![json!("1:1")]);
	// Not finished yet: there is nothing to hand in.
	assert_eq!(stop_at("47.6", hand, ""), vec![json!("1:1")]);
}

// The flip the calm sims of 2026-12-04 found (8 reversals in 16 runs): a hand-in NPC with several spawn spots. The arrow
// leads to the spot it picks (posOf), the one nearest the player, but the On the way list weighed the line to the goal's
// own point, far out of the way, so the list dropped the line the arrow had taken and the arrow went back to the guide.
// One rule measures a line, the point the arrow leads to (leadWorld). The NPC's route point is 370 yd east, a second
// spawn spot lies on the way to the wolves: the line is on the way and the arrow takes it.
#[test]
fn a_hand_in_with_several_spawn_spots_is_measured_to_the_spot_the_arrow_leads_to() {
	let hand = r#"t = "turnin", quest = 60, title = "Candles""#;
	let step = format!(
		r#"{{ title = "Maybell", goals = {{ {{ {hand}, npc = 251, npcName = "Maybell Maclure", qlvl = 5, map = 1429, x = 60, y = 70, spots = {{ {{ x = 60, y = 70, r = 0 }}, {{ x = 47.6, y = 70, r = 0 }} }} }} }} }}"#
	);
	let out = run(
		&guide("", "x = 47.6, y = 20", &step),
		ON,
		r#"
		w.finish(60); stub.fire("QUEST_LOG_UPDATE"); flush()
		at(47.6, 62); at(47.6, 62); stub.advance(2); emit(wp())
		stub.advance(15); emit(wp())"#,
	);
	assert_eq!(out, vec![json!("6:1"), json!("6:1")], "the arrow takes the line and the list keeps it: {out:?}");
}

// What a line is worth, the order of several, and when the arrow lets one go. The detour of OFF_THE_WAY is 20 s when its
// line first shows; the wolves' hunt is 800 yd south. The client's XP for a quest is set with GetQuestLogRewardXP; the
// level bar is 400 XP, so 4 XP is 1 percent of a level.
const XP: &str = r#"XP = {}; GetQuestLogRewardXP = function(id) return XP[id] end"#;
const WIDE: &str = "HopHopQuest.Set(\"behavior.whileHereAimSeconds\", 60); flush()";

fn planner(script: &str) -> Vec<Value> {
	run(&guide("", ON_THE_WAY, ""), "", script)
}

#[test]
fn the_planner_orders_stops_along_the_way_and_gives_each_first_stop_its_best_path() {
	// The player at (0, 0) heads for (0, 1000). Stops 1 and 2 stand 800 yd and 400 yd along the way: the nearer one
	// first and then the other costs nothing, the farther one first walks back 400 yd.
	let out = planner(
		r#"
		local P = HopHopQuest.StopPlanner
		P.x[1], P.y[1], P.value[1] = 0, 800, 5
		P.x[2], P.y[2], P.value[2] = 0, 400, 5
		P.gx[1], P.gy[1], P.gown[1] = 0, 1000, 0
		local first, score, secs = P.Best(2, 1, 0, 0, 1.25 / 7, 10, 60)
		emit({ first, math.floor(secs + 0.5), P.score[2] > P.score[1], P.secs[1] })"#,
	);
	// Stop 1 first can only visit itself (stop 2 after it is 142 s of walking back); stop 2 first visits both.
	assert_eq!(out, vec![json!([2, 0, true, 0])]);
}

#[test]
fn the_planner_weighs_value_against_walking_and_drops_what_passes_the_limit() {
	// Stop 1 is 14 s out of the way and worth a little, stop 2 is 50 s out and worth a lot. Visiting both is 68 s.
	let out = planner(
		r#"
		local P = HopHopQuest.StopPlanner
		P.x[1], P.y[1], P.value[1] = 200, 500, 0.25
		P.x[2], P.y[2], P.value[2] = 400, 500, 10
		P.gx[1], P.gy[1], P.gown[1] = 0, 1000, 0
		local a = P.Best(2, 1, 0, 0, 1.25 / 7, 10, 60)
		local b = P.Best(2, 1, 0, 0, 1.25 / 7, 10, 20)
		local c = P.Best(2, 1, 0, 0, 1.25 / 7, 10, 5)
		emit({ a, b, c or "none", P.score[1] == nil })"#,
	);
	// 60 s: the worthwhile stop first. 20 s: only the cheap stop fits. 5 s: nothing fits.
	assert_eq!(out, vec![json!([2, 1, "none", true])]);
}

#[test]
fn a_line_that_scores_as_the_first_stop_of_a_path_is_on_the_way_now() {
	// Stop 2 alone is 30 s out of the way, over a 20 s limit. Stop 1 is a hand-in that allows 60 s, so the path 2 then 1
	// (58 s) fits: stop 2 scores as its first stop, and the On the way list must not call it off the route.
	let out = planner(
		r#"
		local P = HopHopQuest.StopPlanner
		P.x[1], P.y[1], P.value[1], P.allow[1] = 400, 500, 5, 60
		P.x[2], P.y[2], P.value[2] = 300, 500, 5
		P.gx[1], P.gy[1], P.gown[1] = 0, 1000, 0
		P.Best(2, 1, 0, 0, 1.25 / 7, 10, 20)
		P.allow[1] = nil
		emit({ P.score[2] ~= nil, P.leg[2] or "none", P.leg[1] or "none" })"#,
	);
	assert_eq!(out, vec![json!([true, 0, 0])]);
}

#[test]
fn the_planner_lets_a_stop_with_its_own_seconds_pass_the_limit() {
	// The stop is 50 s out of the way: over a 20 s limit, unless it allows 60 s of its own (a hand-in's seconds).
	let out = planner(
		r#"
		local P = HopHopQuest.StopPlanner
		P.x[1], P.y[1], P.value[1] = 400, 500, 10
		P.gx[1], P.gy[1], P.gown[1] = 0, 1000, 0
		local a = P.Best(1, 1, 0, 0, 1.25 / 7, 10, 20)
		P.allow[1] = 60
		local b, _, secs = P.Best(1, 1, 0, 0, 1.25 / 7, 10, 20)
		P.allow[1] = nil
		emit({ a or "none", b, math.floor(secs + 0.5) })"#,
	);
	assert_eq!(out, vec![json!(["none", 1, 50])]);
}

#[test]
fn the_planner_sees_a_stop_that_costs_less_after_the_guides_next_stop() {
	// Heading for (0, 300), then (400, 300): the stop at (200, 300) is on the second leg. Done now it is 46 s of
	// walking; after the first stop it is free.
	let out = planner(
		r#"
		local P = HopHopQuest.StopPlanner
		P.x[1], P.y[1], P.value[1] = 200, 300, 5
		P.gx[1], P.gy[1], P.gown[1] = 0, 300, 0
		P.gx[2], P.gy[2], P.gown[2] = 400, 300, 0
		local first, score, secs, later = P.Best(1, 2, 0, 0, 1.25 / 7, 10, 60)
		emit({ first, math.floor(secs + 0.5), later > score * 1.3 })"#,
	);
	assert_eq!(out, vec![json!([1, 47, true])]);
}

#[test]
fn the_planner_gives_each_stop_its_cheapest_leg_of_its_own() {
	// Heading for (0, 300), then (400, 300). Stop 1 at (200, 300) is free on the second leg (47 s now); stop 2 at
	// (0, 150) is right on the first leg; stop 3 at (1000, 1000) fits no leg in 60 s.
	let out = planner(
		r#"
		local P = HopHopQuest.StopPlanner
		P.x[1], P.y[1], P.value[1] = 200, 300, 5
		P.x[2], P.y[2], P.value[2] = 0, 150, 5
		P.x[3], P.y[3], P.value[3] = 1000, 1000, 5
		P.gx[1], P.gy[1], P.gown[1] = 0, 300, 0
		P.gx[2], P.gy[2], P.gown[2] = 400, 300, 0
		P.Best(3, 2, 0, 0, 1.25 / 7, 10, 60)
		emit({ P.leg[1], math.floor(P.legSecs[1] + 0.5), P.leg[2], math.floor(P.legSecs[2] + 0.5), P.leg[3] or "none" })"#,
	);
	assert_eq!(out, vec![json!([1, 0, 0, 0, "none"])]);
}

#[test]
fn the_planner_leaves_out_the_guides_stop_that_a_visited_stop_does_the_work_of() {
	// The guide heads for (0, 800) and then (0, 300); stop 1 is the work at (0, 300). Visiting it first and going on
	// to (0, 800) is shorter than the guide's own way (800 yd, then 500 back): no extra walking.
	let out = planner(
		r#"
		local P = HopHopQuest.StopPlanner
		P.x[1], P.y[1], P.value[1] = 0, 300, 5
		P.gx[1], P.gy[1], P.gown[1] = 0, 800, 0
		P.gx[2], P.gy[2], P.gown[2] = 0, 300, 1
		local first, score, secs = P.Best(1, 2, 0, 0, 1.25 / 7, 10, 60)
		emit({ first, secs })"#,
	);
	assert_eq!(out, vec![json!([1, 0])]);
}

#[test]
fn a_quest_worth_little_is_not_worth_a_detour_and_one_worth_more_is() {
	let g = guide("", OFF_THE_WAY, "");
	let little = run(&g, &format!("{ON}\n{WIDE}\n{XP}; XP[7] = 1"), r#"emit(follow(300))"#);
	assert_eq!(little[0][0], json!("1:1 5:1"), "a quarter of a percent of a level for 20 s of walking");
	let more = run(&g, &format!("{ON}\n{WIDE}\n{XP}; XP[7] = 40"), r#"emit(follow(300))"#);
	assert_eq!(more[0][0], json!("1:1 5:1 1:1"), "ten percent of a level for the same walk");
}

#[test]
fn a_line_on_the_way_is_taken_whatever_it_is_worth() {
	let out = run(&guide("", ON_THE_WAY, ""), &format!("{ON}\n{XP}; XP[7] = 1"), r#"emit(follow(300))"#);
	assert_eq!(out, vec![json!(["1:1 5:1 1:1", 790])]);
}

#[test]
fn a_full_quest_log_makes_the_line_that_finishes_a_quest_worth_more() {
	// 1.25 percent of a level: 2.5 for each minute of the 20 s walk, under the 3 it takes; with the log nearly full the
	// hand-in frees a slot and the line counts half as much again.
	let g = guide("", OFF_THE_WAY, "");
	let setup = format!("{ON}\n{WIDE}\n{XP}; XP[7] = 5");
	let roomy = run(&g, &setup, r#"emit(follow(300))"#);
	assert_eq!(roomy[0][0], json!("1:1 5:1"));
	let fillers = "for q = 1000, 1032 do w.onQuest(q, { { text = 'Other: 0/1', type = 'monster', required = 1, fulfilled = 0 } }, 'Other ' .. q) end; flush()";
	let full = run(&g, &format!("{setup}\n{fillers}"), r#"emit(follow(300))"#);
	assert_eq!(full[0][0], json!("1:1 5:1 1:1"));
}

#[test]
fn a_quest_whose_follow_up_the_guide_takes_next_is_worth_more() {
	// The guide's step 6 takes quest 8, which needs quest 7: finishing the vermin now opens it on that pass.
	let follow_up = r#"{ title = "More", goals = { { t = "accept", quest = 8, title = "More Vermin", npc = 12, pre = { 7 }, map = 1429, x = 47.6, y = 30 } } }"#;
	let setup = format!("{ON}\n{WIDE}\n{XP}; XP[7] = 5");
	let plain = run(&guide("", OFF_THE_WAY, ""), &setup, r#"emit(follow(300))"#);
	assert_eq!(plain[0][0], json!("1:1 5:1"));
	let chained = run(&guide("", OFF_THE_WAY, follow_up), &setup, r#"emit(follow(300))"#);
	assert!(chained[0][0].as_str().unwrap().starts_with("1:1 5:1 1:1"), "{chained:?}");
}

#[test]
fn a_stop_the_guide_comes_back_for_saves_the_trip_back_whatever_it_is_worth() {
	// The vermin are the guide's next stop after the wolves: 150 yd off the way, the guide goes south and comes back.
	// Doing them first is shorter than that, so the arrow takes them even for a quest worth almost nothing.
	let g = near("", OFF_THE_WAY, "");
	let off = run(&g, "", r#"emit(follow(300))"#);
	let on = run(&g, &format!("{ON}\n{XP}; XP[7] = 1"), r#"emit(follow(300))"#);
	assert_eq!(off[0][0], json!("1:1 2:1"));
	assert_eq!(on[0][0], json!("1:1 2:1 1:1"));
	assert!(on[0][1].as_i64() < off[0][1].as_i64(), "{on:?} against {off:?}");
}

// 340 yd along the way to the wolves, the vermin 155 yd off it: a detour of about 27 s.
const ABREAST: &str = "at(47.6, 68); at(47.6, 68)";

#[test]
fn of_two_lines_the_arrow_starts_with_the_one_worth_more_not_the_nearer() {
	// The vermin 150 yd east, the candles 90 yd east and farther south (the cheaper detour): the quest worth more leads.
	let candles = r#"{ title = "Candles", goals = { { t = "collect", item = 772, itemName = "Large Candle", count = 3, quest = 60, oi = 1, map = 1429, x = 50.6, y = 74 } } }"#;
	let g = guide("", OFF_THE_WAY, candles);
	let script = format!("flush(); {ABREAST}; emit(wp())");
	let out = run(&g, &format!("{ON}\n{WIDE}\n{XP}; XP[7] = 80; XP[60] = 1"), &script);
	assert_eq!(out, vec![json!(V)]);
	let flipped = run(&g, &format!("{ON}\n{WIDE}\n{XP}; XP[7] = 1; XP[60] = 80"), &script);
	assert_eq!(flipped, vec![json!(X)]);
}

#[test]
fn the_arrow_holds_a_line_while_it_pays_and_lets_it_go_below_the_release_score() {
	let out = run(
		&guide("", OFF_THE_WAY, ""),
		&format!("{ON}\n{WIDE}\n{XP}; XP[7] = 40"),
		&format!(
			r#"
		{ABREAST}
		emit(wp())
		-- Worth 1.25 percent of a level now: 2 for each minute, under the 3 it takes but over the 1.5 it holds.
		XP[7] = 5; stub.advance(6)
		emit(wp())
		-- A quarter of a percent: under the 1.5, so the arrow goes back to the guide.
		XP[7] = 1; stub.advance(6)
		emit(wp())"#
		),
	);
	assert_eq!(out, vec![json!(V), json!(V), json!("1:1")]);
}

#[test]
fn lowering_the_seconds_limit_hands_the_line_back() {
	let out = run(
		&guide("", OFF_THE_WAY, ""),
		&format!("{ON}\n{WIDE}\n{XP}; XP[7] = 40"),
		&format!(
			r#"
		{ABREAST}
		emit(wp())
		HopHopQuest.Set("behavior.whileHereAimSeconds", 20); stub.advance(3)
		emit(wp())"#
		),
	);
	assert_eq!(out, vec![json!(V), json!("1:1")]);
}

// With a wide reach, the player walks 75 yd back from the vermin after getting to 155 yd of them: past the 60 yd
// the arrow tolerates, so it goes back to the guide.
fn walk_away(fork_claims: &str) -> Vec<Value> {
	run(
		&guide("", OFF_THE_WAY, ""),
		&format!("{ON}\n{WIDE}\nHopHopQuest.Set(\"behavior.whileHereRadius\", 400); HopHopQuest.Set(\"fork.courseClaims\", {fork_claims}); flush()\n{XP}; XP[7] = 400"),
		&format!(
			r#"
		{ABREAST}
		emit(wp())
		at(45.0, 68); at(45.0, 68)
		emit(wp())
		stub.advance(10)
		emit(wp())
		stub.advance(30)
		emit(wp())"#
		),
	)
}

#[test]
fn walking_away_from_a_held_line_hands_it_back_and_it_rests_until_the_step_changes() {
	// The Course rests the line until the live step changes: 40 s later it is still not taken.
	assert_eq!(walk_away("true"), vec![json!(V), json!("1:1"), json!("1:1"), json!("1:1")]);
}

#[test]
fn with_one_planner_holding_the_arrow_off_the_line_rests_for_30_s_only() {
	assert_eq!(walk_away("false"), vec![json!(V), json!("1:1"), json!("1:1"), json!(V)]);
}

// The vermin camp: a spot 40 yd wide 150 yd east of the way (52.6, 70), and with `second` another spot 400 yd farther
// south. The player gets to the camp, then works 90 yd west of its centre (49.6, 70): 50 yd from its edge, inside it
// as far as the work goes. That is no walk away from the line.
fn work_the_camp(spots: &str, moves: &str) -> Vec<Value> {
	run(
		&guide("", &format!("x = 52.6, y = 70, spots = {{ {spots} }}"), ""),
		&format!("{ON}\n{WIDE}\nHopHopQuest.Set(\"behavior.whileHereRadius\", 400); HopHopQuest.Set(\"fork.courseClaims\", true); flush()\n{XP}; XP[7] = 400"),
		&format!(
			r#"
		{ABREAST}
		emit(wp())
		{moves}
		stub.advance(10)
		emit(wp())"#
		),
	)
}

#[test]
fn working_the_far_side_of_a_camp_is_no_walk_away_from_the_line() {
	let camp = "{ x = 52.6, y = 70, r = 40 }";
	assert_eq!(work_the_camp(camp, "at(52.6, 70); at(52.6, 70); at(49.6, 70); at(49.6, 70)"), vec![json!(V), json!(V)]);
	// A point with no reach: 90 yd from it is a walk away, as before.
	let point = "{ x = 52.6, y = 70, r = 0 }";
	assert_eq!(work_the_camp(point, "at(52.6, 70); at(52.6, 70); at(49.6, 70); at(49.6, 70)"), vec![json!(V), json!("1:1")]);
}

#[test]
fn going_from_one_spot_of_the_objective_to_another_is_no_walk_away_from_the_line() {
	// The arrow leads to the first spot; the mob is at the second, 400 yd south: the player is on the objective's ground.
	let spots = "{ x = 52.6, y = 70, r = 5 }, { x = 52.6, y = 90, r = 5 }";
	assert_eq!(work_the_camp(spots, "at(52.6, 70); at(52.6, 70); at(52.6, 90); at(52.6, 90)"), vec![json!(V), json!(V)]);
}

#[test]
fn recalibrate_makes_the_arrow_choose_again_at_once() {
	let out = run(
		&guide("", OFF_THE_WAY, ""),
		&format!("{ON}\n{WIDE}\n{XP}; XP[7] = 40"),
		&format!(
			r#"
		{ABREAST}
		emit(wp())
		-- The limit drops under the detour: Recalibrate lets the line go in the same call, with no poll between.
		HopHopQuest.Set("behavior.whileHereAimSeconds", 5)
		local line = E.Recalibrate()
		emit(wp())
		emit(type(line))
		-- It picks again from scratch: with the limit back up, the same call takes the line.
		HopHopQuest.Set("behavior.whileHereAimSeconds", 60)
		E.Recalibrate()
		emit(wp())"#
		),
	);
	assert_eq!(out, vec![json!(V), json!("1:1"), json!("string"), json!(V)]);
}

#[test]
fn recalibrate_without_a_guide_says_nothing_and_with_the_setting_off_leaves_the_guides_arrow() {
	let out = run(&guide("", OFF_THE_WAY, ""), "", r#"at(47.6, 68); at(47.6, 68); E.Recalibrate(); emit(wp())"#);
	assert_eq!(out, vec![json!("1:1")]);
}

// Class quests: a goal for one class is the arrow's detour only for that class.
const CLASS_ONLY: &str = r#"x = 47.6, y = 70, only = { classes = { "WARRIOR" } }"#;

#[test]
fn a_warrior_objective_is_a_detour_for_a_warrior_and_never_for_a_druid() {
	let g = guide("", CLASS_ONLY, "");
	let warrior = run(&g, &format!("w.class, w.className, w.classID = \"WARRIOR\", \"Warrior\", 1\n{ON}"), r#"emit(follow(300))"#);
	assert_eq!(warrior, vec![json!(["1:1 5:1 1:1", 790])]);
	let druid = run(&g, &format!("w.class, w.className, w.classID = \"DRUID\", \"Druid\", 11\n{ON}"), r#"emit(follow(300))"#);
	// Only the wolves: the Druid walks 800 yd (5 yd short of them) and no objective of the Warrior's is aimed.
	assert_eq!(druid, vec![json!(["1:1", 790])]);
}

// Fastest XP (Core/FastestXP.lua) writes whileHereAim, and is for level-range guides only (Own.fastOut): in a Class
// guide the arrow walks the guide as written, in a leveling guide it takes the stop the guide comes back for.
#[test]
fn fastest_xp_takes_the_stop_in_a_leveling_guide_and_leaves_a_class_guide_as_written() {
	let g = near("", OFF_THE_WAY, "");
	let class = g.replacen("pack = \"test\",", "pack = \"test\", category = \"Class\",", 1);
	let set = format!("{XP}; XP[7] = 1\nHopHopQuest.Set(\"behavior.fastestXp\", true); flush()");
	let leveling = run(&g, &set, r#"emit(follow(300))"#);
	let task = run(&class, &set, r#"emit({ follow(300), HopHopQuest.Get("behavior.whileHereAim") })"#);
	assert_eq!(leveling[0][0], json!("2:1 1:1"), "the stop the guide comes back for is taken first");
	assert_eq!(task[0][0][0], json!("1:1 2:1"), "a Class guide is walked as written");
	assert_eq!(task[0][1], json!(true), "the setting itself is still written");
}

// The vermin 150 yd east of the way; going south, the detour is about 22 s at y 66, 27 s at y 68 and 41 s at y 72.
const LIMIT_25: &str = "HopHopQuest.Set(\"behavior.whileHereAimSeconds\", 25); flush()";

#[test]
fn a_held_line_stays_a_little_past_the_seconds_limit_that_took_it_and_a_new_one_does_not_get_that() {
	let g = guide("", OFF_THE_WAY, "");
	let setup = format!("{ON}\n{LIMIT_25}\n{XP}; XP[7] = 40");
	// Taken at 22 s; at 27 s (past the 25 it took) the arrow still holds it; at 41 s (past a quarter more) it lets go.
	let held = run(&g, &setup, "at(47.6, 66); at(47.6, 66); emit(wp()); at(47.6, 68); at(47.6, 68); emit(wp()); at(47.6, 72); at(47.6, 72); emit(wp())");
	assert_eq!(held, vec![json!(V), json!(V), json!("1:1")]);
	// A line first met at 27 s is over the limit: the guide keeps the arrow.
	let fresh = run(&g, &setup, "at(47.6, 68); at(47.6, 68); emit(wp())");
	assert_eq!(fresh, vec![json!("1:1")]);
}

#[test]
fn a_pick_up_on_the_way_to_the_guide_stays_in_the_list_while_the_arrow_holds_a_line_behind_the_player() {
	// The vermin are 40 yd behind the player, the wolves 800 yd ahead, the pick-up on the way to them. Measured against the
	// vermin the pick-up is far out of the way, against the guide's stop it is on the way. While the arrow holds the vermin
	// the pick-up must stay in the list: the held line's path goes through it, and a list that changes with the arrow's own
	// aim lets the arrow go and take the line again at every poll (the travel-aware bench, undead-warlock-33).
	let take = r#"t = "accept", quest = 106, title = "Young Lovers""#;
	let step = format!(r#"{{ title = "Maybell", goals = {{ {{ {take}, npc = 251, npcName = "Maybell Maclure", qlvl = 5, map = 1429, x = 47.6, y = 72 }} }} }}"#);
	let out = run(
		&guide("", "x = 47.6, y = 64", &step),
		&format!("{ON}\n{XP}; XP[7] = 400; XP[106] = 0\nHopHopQuest.Set(\"behavior.whileHereTurninSeconds\", 5); flush()"),
		r#"
		local function listed()
			for _, v in ipairs(E.GetWhileHereList(true)) do if v.quest == 106 then return true end end
			return false
		end
		w.moveTo(1429, 47.6, 66)
		local out = {}
		for _ = 1, 8 do stub.advance(0.6); out[#out + 1] = wp() .. (listed() and "+" or "-") end
		emit(table.concat(out, " "))"#,
	);
	assert_eq!(out, vec![json!("1:1+ 5:1+ 5:1+ 5:1+ 5:1+ 5:1+ 5:1+ 5:1+")]);
}

#[test]
fn the_guides_own_goal_is_not_the_line_the_arrow_took() {
	let g = guide("", OFF_THE_WAY, "");
	let setup = format!("{ON}\n{LIMIT_25}\n{XP}; XP[7] = 40");
	// Off the line the two are one table; on the held line the arrow leads to the vermin and the guide's goal stays the wolves.
	let out = run(
		&g,
		&setup,
		r#"
		local function key(x) return x and (x.stepIndex .. ":" .. x.goalIndex) or "none" end
		emit({ key(E.GuideWaypoint()), E.GuideWaypoint() == E.GetWaypoint() })
		at(47.6, 66); at(47.6, 66)
		emit({ key(E.GetWaypoint()), key(E.GuideWaypoint()), E.GuideWaypoint() == E.GetWaypoint() })
		emit(key(E.GetWaypoint()))"#,
	);
	assert_eq!(out, vec![json!(["1:1", true]), json!(["5:1", "1:1", false]), json!("5:1")]);
}

// Autopilot's hands off (Core/Hands.lua, Own.handsRestId): a walk away from the line the arrow took puts off that
// objective only, until the live step changes, never for the zone. The mode is stood in by its answer alone.
const HANDS: &str = "HopHopQuest.FastestXP.On = function() return true end; flush()";
// The step's quiet aside line shows with the One On the way list off; with it on, the list's row says the same.
const LIST_OFF: &str = "HopHopQuest.Set(\"fork.onTheWayList\", false); flush()";

fn rests() -> &'static str {
	r#"local t = {}; for _, r in ipairs(HopHopQuest.Course.Rests()) do t[#t + 1] = r.id .. "=" .. r.scope end; emit(table.concat(t, " "))"#
}

#[test]
fn with_autopilot_a_walk_away_puts_off_the_objective_only_until_the_step_changes() {
	let out = run(
		&guide("", OFF_THE_WAY, ""),
		&format!("{ON}\n{WIDE}\nHopHopQuest.Set(\"behavior.whileHereRadius\", 400); flush()\n{XP}; XP[7] = 400\n{HANDS}"),
		&format!(
			r#"
		{ABREAST}
		emit(wp())
		at(45.0, 68); at(45.0, 68)
		emit(wp())
		stub.advance(40)
		emit(wp())
		{}"#,
			rests()
		),
	);
	assert_eq!(out[0], json!(V), "the arrow takes the vermin: {out:?}");
	assert_eq!(out[1], json!("1:1"), "walked away: back to the guide: {out:?}");
	assert_eq!(out[2], json!("1:1"), "40 s later it is still put off: {out:?}");
	assert_eq!(out[3], json!("o:7:o1=step"), "the objective rests, not the whole quest, and not for the zone: {out:?}");
}

#[test]
fn with_autopilot_a_second_walk_away_in_the_zone_still_rests_until_the_step_changes_only() {
	// Walk away, then the wolves are done: on the new leg the arrow weighs the vermin again and takes them; a second
	// walk away puts them off for that step only. Without Autopilot the second walk away rests them for the zone.
	let script = format!(
		r#"
		{ABREAST}
		at(45.0, 68); at(45.0, 68)
		w.finish(33); stub.fire("QUEST_LOG_UPDATE"); stub.advance(1.2)
		{ABREAST}
		emit(wp())
		at(45.0, 68); at(45.0, 68)
		emit(wp())
		{}"#,
		rests()
	);
	let setup = format!("{ON}\n{WIDE}\nHopHopQuest.Set(\"behavior.whileHereRadius\", 400); flush()\n{XP}; XP[7] = 400");
	let hands = run(&guide("", OFF_THE_WAY, ""), &format!("{setup}\n{HANDS}"), &script);
	let plain = run(&guide("", OFF_THE_WAY, ""), &setup, &script);
	assert_eq!(hands[0], json!(V), "taken again on the new leg: {hands:?}");
	assert_eq!(hands[2], json!("o:7:o1=step"), "put off for the step only: {hands:?}");
	assert_eq!(plain[0], json!(V), "{plain:?}");
	assert_eq!(plain[2], json!("q:7:work=area"), "without Autopilot: today's zone rest: {plain:?}");
}

#[test]
fn with_autopilot_three_turned_down_lines_do_not_keep_the_arrow_from_weighing_a_fourth() {
	// Three quests worth little, 100 yd east of the player, are in reach from the start and hold every row while in
	// reach. The vermin on the way come in reach later. Without Autopilot only three lines are weighed, so the guide
	// walks to the wolves and comes back for the vermin; with Autopilot the hidden lines get room and the vermin on the
	// way are taken first.
	let low = |q: u32, y: u32| format!(r#"{{ title = "Low {q}", goals = {{ {{ t = "kill", target = "Rat {q}", npc = {q}, count = 5, quest = {q}, oi = 1, map = 1429, x = 51, y = {y} }} }} }},"#);
	let extra = [low(61, 44), low(62, 45), low(63, 46)].concat();
	let g = guide("", ON_THE_WAY, &extra);
	let setup = format!(
		"{ON}\nHopHopQuest.Set(\"behavior.whileHereRadius\", 400); flush()\n{XP}; XP[7] = 400; XP[61] = 1; XP[62] = 1; XP[63] = 1\n\
		w.onQuest(61, {{ 1 }}, \"Low 61\"); w.onQuest(62, {{ 1 }}, \"Low 62\"); w.onQuest(63, {{ 1 }}, \"Low 63\")\n\
		stub.fire(\"QUEST_LOG_UPDATE\"); stub.advance(1.2)"
	);
	let plain = run(&g, &setup, r#"emit(follow(300))"#);
	let hands = run(&g, &format!("{setup}\n{HANDS}"), r#"emit(follow(300))"#);
	// The arrow's stops in order: "5:1 1:1" is the vermin taken on the way to the wolves.
	assert_eq!(plain[0][0], json!("1:1 5:1 6:1"), "three rows full: the vermin are never weighed: {plain:?}");
	assert_eq!(hands[0][0], json!("1:1 5:1 1:1 6:1"), "with Autopilot the vermin on the way are taken: {hands:?}");
}

// Autopilot's aside (Course/Aside.lua, Own.hereWideTick): a spread-out objective of a later step, worth too little for
// the arrow to take it (vermin 150 yd east of the way, worth 1 XP). The live step's quiet line names it, the arrow
// keeps its course, and the line reads the quest log, so a kill on the way counts. Without Autopilot: no aside.
const SPREAD: &str = "x = 52.6, y = 70, spread = true, spots = { { x = 52.6, y = 70, r = 40, n = 4 }, { x = 52.6, y = 60, r = 40, n = 4 } }";

fn aside_run(hands: bool, xp: u32, extra: &str) -> Vec<Value> {
	let setup = format!(
		"{ON}\nHopHopQuest.Set(\"behavior.whileHereRadius\", 400); flush()\n{XP}; XP[7] = {xp}\n\
		w.onQuest(7, {{ {{ text = \"Kobold Vermin slain: 8/10\", required = 10, fulfilled = 8 }} }}, \"Kobold Camp Cleanup\")\n\
		stub.fire(\"QUEST_LOG_UPDATE\"); stub.advance(1.2)\n{extra}\n{}\n{LIST_OFF}",
		if hands { HANDS } else { "" }
	);
	run(
		&guide("", SPREAD, ""),
		&setup,
		r#"
		local function aside() local v = E.GetStepView(E.GetLiveStep()); return v and v.aside or false end
		emit({ wp = wp(), aside = aside() })
		at(47.6, 62); at(47.6, 62)
		emit({ wp = wp(), aside = aside() })
		w.log[7].objectives[1].text = "Kobold Vermin slain: 9/10"; w.progress(7, 1, 9); stub.advance(1.2)
		emit({ wp = wp(), aside = aside() })
		w.progress(7, 1, 10); stub.advance(1.2)
		emit({ wp = wp(), aside = aside() })"#,
	)
}

// The One On the way list on (the default): the spread objective is a row of the list, worked as the player meets it,
// and the step shows no aside line. The arrow keeps its course.
#[test]
fn with_the_list_on_a_spread_objective_is_a_row_worked_as_you_meet_them_and_no_aside() {
	let setup = format!(
		"{ON}\nHopHopQuest.Set(\"behavior.whileHereRadius\", 400); flush()\n{XP}; XP[7] = 1\n\
		w.onQuest(7, {{ {{ text = \"Kobold Vermin slain: 8/10\", required = 10, fulfilled = 8 }} }}, \"Kobold Camp Cleanup\")\n\
		stub.fire(\"QUEST_LOG_UPDATE\"); stub.advance(1.2)\n{HANDS}"
	);
	let out = run(
		&guide("", SPREAD, ""),
		&setup,
		r#"
		at(47.6, 62); at(47.6, 62)
		local v = E.GetStepView(E.GetLiveStep())
		local row = false
		for _, r in ipairs(E.GetWhileHereList()) do if r.quest == 7 then row = r.waySub or "none" end end
		emit({ wp = wp(), aside = v and v.aside or false, row = row })"#,
	);
	assert_eq!(out[0], json!({ "wp": "1:1", "aside": false, "row": "Kill Kobold Vermin as you meet them" }), "{out:?}");
}

#[test]
fn with_autopilot_a_spread_objective_worth_little_is_a_quiet_line_and_the_arrow_keeps_its_course() {
	let out = aside_run(true, 1, "");
	let line = "Kobold Vermin slain: 8/10 · kill Kobold Vermin as you meet them";
	assert_eq!(out[1], json!({ "wp": "1:1", "aside": line }), "in reach: one quiet line, the arrow stays with the wolves: {out:?}");
	assert_eq!(out[2]["aside"], "Kobold Vermin slain: 9/10 · kill Kobold Vermin as you meet them", "a kill on the way counts: {out:?}");
	assert_eq!(out[2]["wp"], "1:1", "{out:?}");
	assert_eq!(out[3]["aside"], false, "done: the line goes: {out:?}");
}

// The same objective worth the walk: the arrow's one worth-it rule takes it, and the arrow says it, so no aside.
#[test]
fn with_autopilot_a_spread_objective_worth_the_walk_is_taken_and_has_no_aside() {
	let out = aside_run(true, 400, WIDE);
	assert_eq!(out[1], json!({ "wp": V, "aside": false }), "{out:?}");
}

#[test]
fn without_autopilot_a_spread_objective_has_no_aside() {
	let out = aside_run(false, 1, "");
	for o in &out {
		assert_eq!(o["aside"], false, "{out:?}");
	}
}

#[test]
fn turning_autopilot_off_with_more_lines_kept_leaves_at_most_three_rows() {
	let low = |q: u32, y: u32| format!(r#"{{ title = "Low {q}", goals = {{ {{ t = "kill", target = "Rat {q}", npc = {q}, count = 5, quest = {q}, oi = 1, map = 1429, x = 51, y = {y} }} }} }},"#);
	let extra = [low(61, 44), low(62, 45), low(63, 46), low(64, 47)].concat();
	let g = guide("", "x = 50, y = 48", &extra);
	let setup = format!(
		"{ON}\nHopHopQuest.Set(\"behavior.whileHereRadius\", 400); flush()\n{XP}; XP[7] = 1; XP[61] = 1; XP[62] = 1; XP[63] = 1; XP[64] = 1\n\
		w.onQuest(61, {{ 1 }}, \"Low 61\"); w.onQuest(62, {{ 1 }}, \"Low 62\"); w.onQuest(63, {{ 1 }}, \"Low 63\"); w.onQuest(64, {{ 1 }}, \"Low 64\")\n\
		local on = true\nHopHopQuest.FastestXP.On = function() return on end\n\
		stub.fire(\"QUEST_LOG_UPDATE\"); stub.advance(1.2)"
	);
	let out = run(
		&g,
		&setup,
		r#"
		stub.advance(2)
		local kept = #E.GetWhileHereList(true)
		on = false; HopHopQuest.Fire("SETTING_CHANGED", "behavior.fastestXp"); stub.advance(1.2)
		emit({ kept = kept, rows = #E.GetWhileHereList() })"#,
	);
	assert!(out[0]["kept"].as_i64().unwrap() > 3, "with Autopilot more lines are kept: {out:?}");
	assert_eq!(out[0]["rows"], 3, "Autopilot off: at most three rows: {out:?}");
}

// The window re-renders the step when its signature changes: the aside's count is part of it, so a kill on the way
// updates the quiet line, in a fight too (the poll waits for the fight to end).
#[test]
fn with_autopilot_a_kill_on_the_way_updates_the_aside_in_the_window() {
	let setup = format!(
		"{ON}\nHopHopQuest.Set(\"behavior.whileHereRadius\", 400); flush()\n{XP}; XP[7] = 1\n\
		w.onQuest(7, {{ {{ text = \"Kobold Vermin slain: 8/10\", required = 10, fulfilled = 8 }} }}, \"Kobold Camp Cleanup\")\n\
		stub.fire(\"QUEST_LOG_UPDATE\"); stub.advance(1.2)\n{HANDS}\n{LIST_OFF}"
	);
	let out = run(
		&guide("", SPREAD, ""),
		&setup,
		r#"
		at(47.6, 62); at(47.6, 62)
		local n = 0
		HopHopQuest.On("STEP_UPDATED", function() n = n + 1 end)
		UnitAffectingCombat = function() return true end
		w.log[7].objectives[1].text = "Kobold Vermin slain: 9/10"; w.progress(7, 1, 9); stub.advance(1.2)
		emit(n)"#,
	);
	assert!(out[0].as_i64().unwrap() >= 1, "the step view updates for the aside's count: {out:?}");
}

// The guide reaches the objective's own step: its goal line says it, so the aside goes at once, not at the next poll
// (in a fight the poll waits).
#[test]
fn with_autopilot_the_aside_goes_when_the_step_becomes_the_objectives_own() {
	let setup = format!(
		"{ON}\nHopHopQuest.Set(\"behavior.whileHereRadius\", 400); flush()\n{XP}; XP[7] = 1\n\
		w.onQuest(7, {{ {{ text = \"Kobold Vermin slain: 8/10\", required = 10, fulfilled = 8 }} }}, \"Kobold Camp Cleanup\")\n\
		stub.fire(\"QUEST_LOG_UPDATE\"); stub.advance(1.2)\n{HANDS}\n{LIST_OFF}"
	);
	let out = run(
		&guide("", SPREAD, ""),
		&setup,
		r#"
		local function aside() local v = E.GetStepView(E.GetLiveStep()); return v and v.aside or false end
		at(47.6, 62); at(47.6, 62)
		local before = aside()
		UnitAffectingCombat = function() return true end
		w.finish(33); at(47.6, 85); at(47.6, 85); at(47.6, 85)
		emit({ before = before, step = E.GetLiveStep(), after = aside() })"#,
	);
	assert!(out[0]["before"].is_string(), "the aside shows on the wolves' step: {out:?}");
	assert_eq!(out[0]["step"], 5, "{out:?}");
	assert_eq!(out[0]["after"], false, "the vermin's own step: no aside, in a fight too: {out:?}");
}

// The routing review of 2026-12-02, finding 4: the arrow's planner searches four lines (StopPlanner.MAX). With more
// rows kept, the four it searches are the ones whose own leg pays most, not the nearest four. The vermin (a next step
// of the route) rank first and are off the way. Five quests worth little stand 60 to 100 yd east of the player. The
// ogres, worth more, stand 300 yd ahead on the way, a later step: the seventh line. Before, the planner searched the
// vermin and the three nearest quests worth little, so the ogres had no place on the way, the list hid them and the
// arrow never weighed them.
#[test]
fn with_autopilot_a_line_ahead_on_the_route_is_weighed_when_nearer_lines_fill_the_planners_four() {
	let low =
		|q: u32, x: &str, y: u32| format!(r#"{{ title = "Low {q}", goals = {{ {{ t = "kill", target = "Rat {q}", npc = {q}, count = 5, quest = {q}, oi = 1, map = 1429, x = {x}, y = {y} }} }} }},"#);
	let mut extra = [low(61, "49.6", 56), low(62, "49.6", 57), low(63, "49.6", 58), low(64, "49.6", 59), low(65, "49.6", 60)].concat();
	extra.push_str(&low(66, "47.6", 75));
	let g = guide("", OFF_THE_WAY, &extra);
	let mut setup = format!("{ON}\n{HANDS}\nHopHopQuest.Set(\"behavior.whileHereRadius\", 400); flush()\n{XP}; XP[7] = 1; XP[66] = 400\n");
	for q in 61..=66 {
		if q < 66 {
			setup.push_str(&format!("XP[{q}] = 1\n"));
		}
		setup.push_str(&format!("w.onQuest({q}, {{ 1 }}, \"Low {q}\")\n"));
	}
	setup.push_str("stub.fire(\"QUEST_LOG_UPDATE\"); stub.advance(1.2)");
	let out = run(
		&g,
		&setup,
		r#"
		at(47.6, 60); at(47.6, 60)
		for _ = 1, 4 do flush() end
		local rows, ogres = 0, "not shown"
		for _, v in ipairs(E.GetWhileHereList(true)) do
			rows = rows + 1
			if v.quest == 66 then ogres = v.way or "no answer" end
		end
		emit({ rows, ogres, wp() })"#,
	);
	assert_eq!(out, vec![json!([7, "now", "11:1"])], "the ogres on the way are weighed and taken: {out:?}");
}

// One heading for every planner (the routing review of 2026-12-02, finding 3): while a point of the player's own (or a
// trip) holds the arrow, "on the way" is measured to where the arrow leads, not to the guide's goal behind it. The
// vermin 150 yd east of the way to the wolves are off the guide's route, and right on the way to a point east of them.
#[test]
fn while_a_point_of_the_players_holds_the_arrow_the_list_measures_the_way_to_that_point() {
	let script = format!("at(47.6, 68)\nHopHopQuest.Nav.SetTarget(1429, 60, 70, \"East\"); flush()\n{WAY}\nHopHopQuest.Nav.ReleaseTarget(); flush()\n{WAY}");
	let out = emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: WORLD.into(),
		addons: vec![Addon::files("HopHopQuest", &["Core/Core.xml", "Theme/Theme.xml", "Nav/Nav.xml"])],
		saved: vec![("HopHopQuest".into(), r#"HopHopQuestCharDB = { schema = 1, guide = "test/detour" }"#.into())],
		script: [TEST_PACK, TEST_SOURCE, &guide("", OFF_THE_WAY, ""), HELPERS, "stub.login()", r#"stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)"#, &script].join("\n"),
		..Default::default()
	});
	assert_eq!(out[0][1][0][0], "now", "on the way to the point: {out:?}");
	assert_eq!(out[1][1], json!([["off", "none"]]), "back on the guide: off its route: {out:?}");
}

// The Tauren Hardcore evening of 2026-12-02 (seed 3): Autopilot leaves "Take nearby objectives" as the player has it on a
// Hardcore character, so the arrow took nothing and the hand-ins of step 39 were left behind after the trip (176 XP a minute
// against 240). A hand-in or a pick-up has no risk, so the arrow still takes them. A kill near mobs stays the player's own.
const HARDCORE: &str = "C_GameRules = { IsHardcoreActive = function() return true end }; HopHopQuest.Set(\"behavior.fastestXp\", true); HopHopQuest.Set(\"behavior.stepReorder\", false); flush()";

fn hardcore_stop(x: &str, goal: &str, script: &str) -> Vec<Value> {
	let step = format!(r#"{{ title = "Maybell", goals = {{ {{ {goal}, npc = 251, npcName = "Maybell Maclure", qlvl = 5, map = 1429, x = {x}, y = 70 }} }} }}"#);
	run(&guide("", "x = 47.6, y = 20", &step), HARDCORE, &format!("emit(HopHopQuest.Get(\"behavior.whileHereAim\"))\n{script}\nat(47.6, 62); at(47.6, 62); stub.advance(2); emit(wp())"))
}

#[test]
fn with_autopilot_on_hardcore_a_hand_in_or_a_pick_up_on_the_way_is_taken_and_the_kill_is_left() {
	let hand = r#"t = "turnin", quest = 60, title = "Candles""#;
	let take = r#"t = "accept", quest = 106, title = "Young Lovers""#;
	let done = "w.finish(60); stub.fire(\"QUEST_LOG_UPDATE\"); flush()";
	assert_eq!(hardcore_stop("47.6", hand, done), vec![json!(false), json!("6:1")], "the finished quest is handed in on the way");
	assert_eq!(hardcore_stop("47.6", take, ""), vec![json!(false), json!("6:1")], "the pick-up on the way is taken");
	assert_eq!(hardcore_stop("47.6", hand, ""), vec![json!(false), json!("1:1")], "nothing to hand in: the guide's way");
	// The vermin on the way are a kill: the setting stays off, the arrow walks the guide.
	let out = run(&guide("", ON_THE_WAY, ""), HARDCORE, r#"emit(follow(300))"#);
	assert_eq!(out, vec![json!(["1:1 5:1", 1090])], "the kill is the player's own: the guide walks to the wolves and back");
}

// The flip the sim thread found (the Human rogue evening, seed 3, 2026-12-02): a work line that scores only as the first stop
// of a path through a hand-in (the path takes the hand-in's own seconds) was taken, and once held it had only its own
// allowance, so the path fell over the limit, the arrow gave the line up, took the hand-in alone, and took the line again
// at every poll. A taken line now keeps the seconds of the path that took it while the limit stays (Own.autoTookSecs).
#[test]
fn a_line_taken_through_a_hand_ins_path_stays_held_and_the_arrow_does_not_flip() {
	let hand = r#"t = "turnin", quest = 60, title = "Candles""#;
	let step = format!(r#"{{ title = "Maybell", goals = {{ {{ {hand}, npc = 251, npcName = "Maybell Maclure", qlvl = 5, map = 1429, x = 58, y = 62 }} }} }}"#);
	let out = run(
		&guide("", "x = 52.6, y = 55", &step),
		&format!("{ON}\n{XP}; XP[7] = 40; XP[60] = 40"),
		r#"
		w.finish(60); stub.fire("QUEST_LOG_UPDATE"); flush()
		at(50, 60)
		local changes, last = 0, nil
		for _ = 1, 40 do stub.advance(0.6); local k = wp(); if k ~= last then changes = changes + 1; last = k end end
		emit(changes)"#,
	);
	// The arrow settles on a stop: a few changes at most (taking the line, then the hand-in), never one for every poll.
	assert!(out[0].as_u64().unwrap() <= 4, "the arrow flipped between the lines: {out:?}");
}

// The On the way list holds a row's place like the arrow holds a line (Own.AIM_HOLD_SLACK): a line the route passes stays
// on the way a little past the seconds limit, and a line off the route comes back only under the limit itself. Before,
// both used the one limit, so a line at its edge went on and off the route at every few polls, and with Autopilot on its
// row came and went while the player stood still (the Barrens report of 2026-12-03: Plainstrider Kidney at 14 s, then
// over 15 s, against a limit of 15 s). The arrow's take is not changed: it still asks the limit itself.
#[test]
fn a_row_on_the_way_stays_a_little_past_the_seconds_limit_and_a_row_off_the_route_comes_back_only_under_it() {
	let g = guide("", OFF_THE_WAY, "");
	// Measure only (Take nearby objectives off): 22 s at y 66, 27 s at y 68, 41 s at y 72, against a limit of 25 s.
	let walk = run(&g, LIMIT_25, &format!("at(47.6, 66)\n{WAY}\nat(47.6, 68)\n{WAY}\nat(47.6, 72)\n{WAY}\nat(47.6, 68)\n{WAY}\nat(47.6, 66)\n{WAY}"));
	let ways: Vec<Value> = walk.iter().map(|v| v[1][0][0].clone()).collect();
	assert_eq!(ways, vec![json!("now"), json!("now"), json!("off"), json!("off"), json!("now")], "{walk:?}");
	// A line first met at 27 s is off the route: the hold is for a line the route already passed.
	let fresh = run(&g, LIMIT_25, &format!("at(47.6, 68)\n{WAY}"));
	assert_eq!(fresh[0][1][0][0], json!("off"), "{fresh:?}");
}

// With Autopilot on, the row of a line worth too little for the arrow to take stays in the window while the player stands
// at the limit's edge. The arrow stays with the guide throughout.
#[test]
fn with_autopilot_a_row_at_the_seconds_limit_edge_does_not_come_and_go() {
	let g = guide("", OFF_THE_WAY, "");
	let shown = r#"
for _ = 1, 4 do flush() end
local n = 0
for _, v in ipairs(E.GetWhileHereList()) do if v.quest == 7 then n = n + 1 end end
emit({ n, wp() })"#;
	let setup = format!("{LIMIT_25}\n{HANDS}\n{XP}; XP[7] = 1\nHopHopQuest.Set(\"behavior.whileHereAim\", true); flush()");
	let out = run(&g, &setup, &format!("at(47.6, 66)\n{shown}\nat(47.6, 68)\n{shown}\nat(47.6, 66)\n{shown}\nat(47.6, 68)\n{shown}"));
	let row = json!([1, "1:1"]);
	assert_eq!(out, vec![row.clone(), row.clone(), row.clone(), row]);
}

// An objective is worked anywhere in its camp (Own.hereWorkPlace): the planner measures to the nearest point of the camp's
// edge, the player's own place inside it, for a line the arrow holds and one it may take alike. Before, a held line
// measured to the centre of the spot the arrow led to, so a player working a wide camp away from its centre was handed
// back at the seconds limit and taken again a few seconds later (the Thousand Needles report of 2026-12-03: Unrefined Ore
// Sample, a camp of 189 yd, the player 60 yd from its centre, four takes in seven minutes).
const WIDE_CAMP: &str = "x = 52.6, y = 70, spots = { { x = 52.6, y = 70, r = 120, n = 4 } }";

#[test]
fn inside_a_wide_camp_the_line_is_on_the_way_and_the_arrow_keeps_it_while_the_player_works_away_from_its_centre() {
	let g = guide("", WIDE_CAMP, "");
	// 108 yd west of the camp's centre, inside its 120 yd: no extra walking to work it.
	let way = run(&g, "", &format!("at(49.0, 70)\n{WAY}"));
	assert_eq!(way[0][1][0][0], json!("now"), "{way:?}");
	// Taken while the player stands in the camp, held while the player works its west side, north to south.
	let held = run(
		&g,
		&format!("{ON}\n{XP}; XP[7] = 40"),
		"at(51.0, 70); at(51.0, 70); local out = { wp() }\nfor _, y in ipairs({ 68, 66, 70, 72, 74, 70 }) do at(49.2, y); at(49.2, y); out[#out + 1] = wp() end\nemit(out)",
	);
	assert_eq!(held, vec![json!([V, V, V, V, V, V, V])]);
}

// What the On the way card leads on to (Engine.WayTo, the Atlas card's heading): the guide goal's subject while the arrow
// follows the guide, nothing while it holds an On the way line or a point set by hand (the row or the banner names those).
#[test]
fn the_on_the_way_card_names_the_guides_goal_and_nothing_while_the_arrow_is_elsewhere() {
	let g = guide("", ON_THE_WAY, "");
	let out = run(
		&g,
		"",
		r#"
		local function to() return E.WayTo() or "none" end
		local a = to()
		HopHopQuest.Set("behavior.whileHereAim", true); flush(); at(47.6, 65); at(47.6, 65)
		local b = { wp(), to() }
		HopHopQuest.Set("behavior.whileHereAim", false); flush(); flush()
		-- A point set by hand holds the heading (Own.headingHeld reads these two of Nav).
		HopHopQuest.Nav = HopHopQuest.Nav or {}
		local N = HopHopQuest.Nav
		N.IsOverride, N.GetTargetWorld = function() return true end, N.GetTargetWorld or function() return 0, 0, 0 end
		emit({ a, b, to() })"#,
	);
	assert_eq!(out, vec![json!(["Young Wolf", [V, "none"], "none"])]);
}

// The Still to do rows' verdict (fork.worthIt, Engine Own.tripWorth): a trip back to a quest left behind is worth it
// when its XP a minute, over the walk there and back and its work, is 1.5 times the route's own (Own.routeRate: the XP
// the guide's next steps hand in over the minutes of their walk and work). Here the route hands in two quests at the
// wolves, and the vermin of quest 7, left behind, are about 520 yd away.
const HAND_INS: &str = r#"{ title = "Hand in", goals = { { t = "turnin", quest = 33, title = "Q33", npc = 533, map = 1429, x = 47.6, y = 85 }, { t = "turnin", quest = 60, title = "Q60", npc = 560, map = 1429, x = 47.6, y = 85 } } },"#;
// The player skipped the wolves, the stops and the vermin by hand: the live step is the hand-ins, so the vermin are
// behind it (Own.behindList leaves out work of a step still ahead of the live one).
const BEHIND: &str = r#"HopHopQuest.CharState().skipped = { ["test/detour"] = { [1] = true, [2] = true, [3] = true, [4] = true, [5] = true } }
flush()
HopHopQuest.CharState().behind = { ["test/detour"] = { [7] = true } }
local out = {}
for _, b in ipairs(E.GetBehind()) do out[#out + 1] = { b.quest, b.worth and math.floor(b.worth * 10 + 0.5) / 10 or false } end
emit(out)"#;

#[test]
fn a_still_to_do_row_says_if_the_trip_back_pays_more_than_the_route() {
	let g = guide("", OFF_THE_WAY, HAND_INS);
	let xp = format!("{XP}; XP[33], XP[60] = 10, 10");
	// Worth 10 percent of a level for about four minutes there and back: far more than the route's own pace.
	let rich = run(&g, &format!("{xp}; XP[7] = 40"), BEHIND);
	assert!(rich[0][0][1].as_f64().is_some_and(|r| r >= 1.5), "{rich:?}");
	// Worth a quarter of a percent: under the route's own pace.
	let poor = run(&g, &format!("{xp}; XP[7] = 1"), BEHIND);
	assert!(poor[0][0][1].as_f64().is_some_and(|r| r < 1.5), "{poor:?}");
	// With the switch off, the row says only where the quest is.
	let off = run(&g, &format!("{xp}; XP[7] = 40\nHopHopQuest.Set(\"fork.worthIt\", false)"), BEHIND);
	assert_eq!(off[0], json!([[7, false]]), "{off:?}");
}

#[test]
fn a_still_to_do_row_gives_no_verdict_while_the_routes_hand_in_xp_is_not_known() {
	// The route's hand-ins have no known XP: the route's rate is a guess, so there is nothing to weigh the trip against.
	let out = run(&guide("", OFF_THE_WAY, HAND_INS), &format!("{XP}; XP[7] = 40"), BEHIND);
	assert_eq!(out[0], json!([[7, false]]), "{out:?}");
}

// The row's seconds ("On your way · +30 s") are the planner's own number, which moves as the player walks. The list draws
// from events, so a change of the rounded seconds with the line's place unchanged asks the window to draw again
// (WHILE_HERE_SECS): the row never keeps the number it drew with while the report and the planner say another.
#[test]
fn a_row_that_says_seconds_is_drawn_again_when_the_seconds_move() {
	let setup = format!("{ON}\nHopHopQuest.Set(\"behavior.whileHereAimSeconds\", 90); flush()");
	let out = run(
		&guide("", OFF_THE_WAY, ""),
		&setup,
		r#"
		local n = { changed = 0, secs = 0 }
		HopHopQuest.On("WHILE_HERE_CHANGED", function() n.changed = n.changed + 1 end)
		HopHopQuest.On("WHILE_HERE_SECS", function() n.secs = n.secs + 1 end)
		local function sub()
			for _, r in ipairs(E.GetWhileHereList()) do if r.quest == 7 then return (r.waySub or "none") end end
			return "no row"
		end
		at(47.6, 69); flush()
		local first, before = sub(), n.secs
		for _, y in ipairs({ 68, 67, 66, 65, 64 }) do at(47.6, y); flush() end
		local last, moved = sub(), n.secs - before
		local still = n.secs
		flush(); flush()
		emit({ first, last, moved, n.secs - still })"#,
	);
	assert_eq!(out[0][0], "On your way \u{b7} +30 s", "{out:?}");
	assert_eq!(out[0][1], "On your way \u{b7} +19 s", "{out:?}");
	assert!(out[0][2].as_i64().unwrap() >= 3, "each move of the seconds asks the window to draw again: {out:?}");
	assert_eq!(out[0][3], 0, "standing still asks nothing: {out:?}");
}
