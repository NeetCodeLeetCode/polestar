//! fork.liveOrder (addon/HopHopQuest/Core/Engine.lua, Own.liveFill; Core/Course/Solve.lua): the reorder's poll with units
//! of one goal and the Course's solver. The guide, its steps and its progress do not change: the step of the best
//! order's first goal is put on screen and the arrow leads to that goal. Off by default. The tests walk a simulated
//! player that follows only the arrow, at 7 yd/s. Real Core manifest, stub world.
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

const HELPERS: &str = r#"
E = HopHopQuest.Engine
w = stub.world
function flush() stub.advance(0.6) end
function at(x, y) w.moveTo(1429, x, y); stub.advance(1.2) end
function shown() return E.GetStepIndex() end
-- The goal the arrow leads to, as "step:goal".
function led() local x = E.GetWaypoint(); return x and (x.stepIndex .. ":" .. x.goalIndex) or false end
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

fn kill(title: &str, quest: u32, npc: u32, x: f64, y: f64) -> String {
	format!(r#"{{ t = "kill", target = "{title}", npc = {npc}, count = 8, quest = {quest}, oi = 1, map = 1429, x = {x}, y = {y} }}"#)
}

fn step(title: &str, goals: &[String]) -> String {
	format!(r#"{{ title = "{title}", goals = {{ {} }} }},"#, goals.join(", "))
}

fn guide(steps: &str, quests: &str) -> String {
	format!(
		r#"
HopHopQuest.RegisterGuide({{ id = "test/order", pack = "test", title = "Order", minLevel = 1, maxLevel = 10, steps = {{ {steps} }} }})
QUEST = {{ {quests} }}
"#
	)
}

fn run(guide: &str, setup: &str, script: &str) -> Vec<Value> {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: WORLD.into(),
		addons: vec![Addon::files("HopHopQuest", &["Core/Core.xml"])],
		saved: vec![("HopHopQuest".into(), r#"HopHopQuestCharDB = { schema = 1, guide = "test/order" }"#.into())],
		script: [TEST_PACK, TEST_SOURCE, guide, HELPERS, "stub.login()", r#"stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)"#, setup, script].join("\n"),
		..Default::default()
	})
}

const ON: &str = r#"HopHopQuest.Set("fork.liveOrder", true); flush(); flush()"#;

// The wolves 800 yd south of the player. Then one step with two goals: the vermin 500 yd south and the candles 40 yd
// from the player. The guide walks 800 yd out, 300 back and 460 back again; the shortest walk takes the candles first.
fn two_in_one_step() -> String {
	let steps = format!("{}{}", step("Wolves", &[kill("Wolves", 33, 299, 47.6, 85.0)]), step("Camp", &[kill("Vermin", 7, 6, 47.6, 70.0), kill("Candles", 60, 12, 47.6, 47.0)]));
	guide(&steps, r#"["1:1"] = 33, ["2:1"] = 7, ["2:2"] = 60"#)
}

#[test]
fn off_by_default_the_guide_is_walked_in_its_own_order() {
	let out = run(&two_in_one_step(), "", r#"emit(HopHopQuest.Get("fork.liveOrder")); emit(follow(400)[1])"#);
	assert_eq!(out, vec![json!(false), json!("1:1 2:1 2:2")]);
}

#[test]
fn a_goal_of_a_later_step_comes_first_when_the_walk_to_it_is_shorter() {
	// A step is a unit of the step reorder: the camp step is entered at the vermin, 500 yd out, so it never moves.
	// The live order moves the candles alone.
	let out = run(&two_in_one_step(), ON, r#"emit(shown()); emit(led()); emit(follow(400))"#);
	assert_eq!(out[0], json!(2));
	assert_eq!(out[1], json!("2:2"));
	let walked = out[2][1].as_f64().unwrap();
	assert_eq!(out[2][0], json!("2:2 2:1 1:1"));
	// 40 yd to the candles, 460 to the vermin, 300 on to the wolves: about 800 yd, not 1560.
	assert!(walked < 900.0, "walked {walked} yd");
}

#[test]
fn the_step_reorder_alone_cannot_do_it() {
	let out = run(&two_in_one_step(), r#"HopHopQuest.Set("behavior.stepReorder", true); flush(); flush()"#, r#"emit(led())"#);
	assert_eq!(out, vec![json!("1:1")]);
}

#[test]
fn a_goal_whose_quest_is_not_in_the_log_waits_for_the_goals_before_it() {
	// Quest 99 is not in the log and nothing in the window takes it: its goal cannot be done first.
	let steps = format!("{}{}", step("Wolves", &[kill("Wolves", 33, 299, 47.6, 85.0)]), step("Camp", &[kill("Ghost", 99, 6, 47.6, 47.0)]));
	let out = run(&guide(&steps, r#"["1:1"] = 33"#), ON, r#"emit(shown()); emit(led())"#);
	assert_eq!(out, vec![json!(1), json!("1:1")]);
}

#[test]
fn a_flight_between_steps_is_a_wall_nothing_moves_across() {
	let steps = format!(
		"{}{}{}",
		step("Wolves", &[kill("Wolves", 33, 299, 47.6, 85.0)]),
		r#"{ title = "Fly", goals = { { t = "fly", location = "Stormwind City" } } },"#,
		step("Camp", &[kill("Candles", 60, 12, 47.6, 47.0)])
	);
	let out = run(&guide(&steps, r#"["1:1"] = 33, ["3:1"] = 60"#), ON, r#"emit(shown()); emit(led())"#);
	assert_eq!(out, vec![json!(1), json!("1:1")]);
}

#[test]
fn when_the_guides_order_is_the_shortest_nothing_changes() {
	let steps = format!("{}{}", step("Near", &[kill("Candles", 60, 12, 47.6, 55.0)]), step("Far", &[kill("Wolves", 33, 299, 47.6, 85.0)]));
	let out = run(&guide(&steps, r#"["1:1"] = 60, ["2:1"] = 33"#), ON, r#"emit(shown()); emit(follow(400)[1])"#);
	assert_eq!(out, vec![json!(1), json!("1:1 2:1")]);
}

#[test]
fn a_hand_in_that_pays_comes_before_work_that_pays_later_and_the_quest_stays_in_order() {
	// Quest 7 is ready to hand in (its work is done); quest 33's work is far out. The hand-in is on the way.
	let steps = format!(
		"{}{}",
		step("Wolves", &[kill("Wolves", 33, 299, 47.6, 85.0)]),
		step("Hand in", &[r#"{ t = "turnin", npc = 6, quest = 7, title = "Kobold Camp Cleanup", map = 1429, x = 47.6, y = 50.0 }"#.to_string()])
	);
	let out = run(&guide(&steps, r#"["1:1"] = 33"#), r#"w.finish(7); stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)"#, &format!("{ON}\nemit(shown()); emit(led())"));
	assert_eq!(out, vec![json!(2), json!("2:1")]);
}

#[test]
fn the_player_looking_at_a_step_is_theirs() {
	let out = run(&two_in_one_step(), ON, r#"E.Goto(1); flush(); at(47.6, 45.1); emit(shown())"#);
	assert_eq!(out, vec![json!(1)]);
}

// The goal the live order leads to belongs to the guide it was chosen in. On another tab whose order the live order
// leaves as it is, the routing state (and the routing report's "the arrow leads to") names no goal; back on the first
// tab, the arrow leads to its goal again.
#[test]
fn the_led_goal_stays_with_its_guide_when_the_tab_changes() {
	let other = r#"HopHopQuest.RegisterGuide({ id = "test/other", pack = "test", title = "Other", minLevel = 1, maxLevel = 10, steps = {
	{ title = "Near", goals = { { t = "kill", target = "Candles", npc = 12, count = 8, quest = 60, oi = 1, map = 1429, x = 47.6, y = 47.0 } } },
} })"#;
	let script = format!(
		r#"{other}
local function lead() local g = E.RoutingState().reorder.ledGoal; return g and (g.quest .. "@" .. g.step) or false end
emit({{ led(), lead() }})
E.OpenTab("test/other", true, true); flush(); flush()
emit({{ E.GetGuide() and E.GetGuide().id, lead() }})
E.OpenTab("test/order", true, true); flush(); flush()
emit({{ led(), lead() }})"#
	);
	let out = run(&two_in_one_step(), ON, &script);
	assert_eq!(out[0], json!(["2:2", "60@2"]), "{out:?}");
	assert_eq!(out[1], json!(["test/other", false]), "{out:?}");
	assert_eq!(out[2], json!(["2:2", "60@2"]), "{out:?}");
}
