//! Scenarios of play against the route code (forge_addontest::scenario): a simulated player follows the arrow while
//! a list of timed events happens (a fight, a death, a flight, quest progress, a setting flipped, a click on Skip),
//! and the rules of tests/lua/scenario_rules.lua are checked on every frame. Each test names the evening it plays;
//! a fault prints the rule, the second and the frames around it.

use forge_addontest::scenario::{camp_guide, check, off_the_way_guide, on_the_way_guide, play, played, reorder_guide, scale, seeds, Hunt, AUTOPILOT_ON, HANDS_OFF, REORDER_ON, TAKE_DETOURS};
use serde_json::json;

#[test]
fn a_calm_walk_breaks_no_rule() {
	let out = play(&off_the_way_guide(), TAKE_DETOURS, "{}", 240);
	assert_eq!(out, Vec::<String>::new(), "{}", out.join("\n"));
}

// The calm walk must not be an empty one: the arrow takes the vermin off the way, the strip says so, both quests end.
#[test]
fn a_calm_walk_takes_the_vermin_off_the_way_and_the_strip_says_so() {
	let p = played(&off_the_way_guide(), TAKE_DETOURS, "events = {}", 240);
	assert!(p.stats["held"].as_u64().unwrap() > 0, "no line was ever held: {}", p.stats);
	assert!(p.stats["strip"].as_u64().unwrap() > 0, "the strip never showed: {}", p.stats);
	assert_eq!(p.stats["closed"], json!([7, 33]), "{}", p.stats);
}

// Random evenings: the same seed gives the same events, so a failure names its seed and can be played again.
#[test]
fn random_evenings_break_no_rule() {
	let mut hunt = Hunt::default();
	for seed in seeds(24) {
		let (count, secs) = (scale(8), scale(200));
		let p = played(&off_the_way_guide(), TAKE_DETOURS, &format!("events = SCN.fuzz({seed}, {{ count = {count}, seconds = {secs} }}), seed = {seed}"), secs + 40);
		hunt.seed(&format!("seed {seed}"), &p.broke);
	}
	hunt.finish();
}

// The On the way toast is up (Autopilot off), then the player turns Autopilot on: the toast goes at once, not when its
// ten seconds end. The walk is the first minute of the random evening of seed 362 of the long set.
#[test]
fn turning_autopilot_on_with_the_toast_up_takes_the_toast_down() {
	let events = r#"{
		{ at = 6, kind = "set", key = "behavior.fastestXp", value = true },
		{ at = 17, kind = "wander", secs = 15, x = 52, y = 62 },
		{ at = 23, kind = "set", key = "behavior.fastestXp", value = false },
		{ at = 56, kind = "set", key = "behavior.fastestXp", value = true },
	}"#;
	let p = played(&off_the_way_guide(), TAKE_DETOURS, &format!("events = {events}"), 80);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
	assert!(p.stats["toast"].as_u64().unwrap_or(0) > 0 || p.stats["held"].as_u64().unwrap() > 0, "the arrow never took a line: {}", p.stats);
}

// The rules themselves, on frames made by hand: each one breaks on the fault it names and on nothing near it.
// The arrow's place is at 50, 50 and the player 30 yd south of it in `at_target`'s frames unless said.
mod rules {
	use super::check;

	const HELD: &str = "held = { quest = 7, key = \"q7\", secs = 30 }, arrow = { key = \"5:1\", x = 50, y = 50 }";
	const GONE: &str = "arrow = { key = \"1:1\", x = 50, y = 70 }";

	fn released(player_y: &str, state: &str) -> Vec<String> {
		check(&format!("{{ fr(0, {{ y = {player_y}, step = 1, {HELD} }}), fr(0.5, {{ y = {player_y}, step = 1, {GONE} }}) }}"), state)
	}

	#[test]
	fn a_line_let_go_at_its_place_with_its_work_open_breaks_no_release_at_target() {
		let out = released("50.5", "{}");
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("no-release-at-target"), "{out:?}");
	}

	fn names(quest: u32, goal_quest: u32, frames: u32) -> Vec<String> {
		let one = |t: f64| format!("fr({t}, {{ arrow = {{ key = \"1:1\", x = 50, y = 50, quest = {quest}, goalQuest = {goal_quest} }} }})");
		let list: Vec<String> = (0..frames).map(|i| one(i as f64 * 0.5)).collect();
		check(&format!("{{ {} }}", list.join(", ")), "{}")
	}

	#[test]
	fn an_arrow_that_names_another_quest_than_its_goal_for_two_frames_breaks_arrow_names_its_goal() {
		let out = names(7001, 7007, 2);
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("arrow-names-its-goal"), "{out:?}");
		// One frame of lag after a reload, and an arrow that names its goal, are no fault.
		assert_eq!(names(7001, 7007, 1), Vec::<String>::new());
		assert_eq!(names(7007, 7007, 4), Vec::<String>::new());
	}

	#[test]
	fn a_line_let_go_far_from_its_place_is_a_walk_away_not_a_fault() {
		assert_eq!(released("56", "{}"), Vec::<String>::new());
	}

	#[test]
	fn a_line_let_go_after_its_quest_was_done_or_skipped_is_not_a_fault() {
		assert_eq!(released("50.5", "{ closed = { [7] = 0.2 } }"), Vec::<String>::new());
		assert_eq!(released("50.5", "{ skipped = { [7] = 0.2 } }"), Vec::<String>::new());
	}

	// The step reorder shows step 2; its open goals are worked at 50, 50 (a camp of 40 yd across) and the player is 30 yd
	// from it. With no release for a walk away, or with the player far from the ground, nothing broke.
	fn handed_back(player_y: &str, why: &str) -> Vec<String> {
		let shown = "reorder = { shown = 2, places = { { x = 50, y = 50, r = 20 } } }";
		let back = format!("reorder = {{ released = \"{why}\" }}");
		check(&format!("{{ fr(0, {{ y = {player_y}, {shown} }}), fr(0.5, {{ y = {player_y}, {back} }}) }}"), "{}")
	}

	#[test]
	fn a_step_handed_back_as_a_walk_away_at_its_goals_breaks_reorder_keeps_the_step_at_work() {
		let out = handed_back("50.5", "went back to the live step: you walked away from the shown step, it rests");
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("reorder-keeps-the-step-at-work"), "{out:?}");
	}

	#[test]
	fn a_step_handed_back_far_from_its_goals_or_for_another_reason_is_not_a_fault() {
		assert_eq!(handed_back("56", "went back to the live step: you walked away from the shown step, it rests"), Vec::<String>::new());
		assert_eq!(handed_back("50.5", "went back to the live step: the guide's order is as good"), Vec::<String>::new());
	}

	fn flips(extra: &str, state: &str) -> Vec<String> {
		let a = "arrow = { key = \"1:1\", x = 50, y = 90 }";
		let b = "arrow = { key = \"5:1\", x = 50, y = 60 }";
		check(&format!("{{ fr(0, {{ {a} }}), fr(5, {{ {b} }}), fr(10, {{ {a}{extra} }}) }}"), state)
	}

	#[test]
	fn an_arrow_that_goes_to_a_then_b_then_a_within_thirty_seconds_breaks_no_flip_flop() {
		let out = flips("", "{}");
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("no-flip-flop"), "{out:?}");
	}

	#[test]
	fn work_that_ended_or_a_player_who_walked_off_in_between_is_not_a_flip() {
		assert_eq!(flips("", "{ closed = { [7] = 7 } }"), Vec::<String>::new());
		let a = "arrow = { key = \"1:1\", x = 50, y = 90 }";
		let b = "arrow = { key = \"5:1\", x = 50, y = 60 }";
		let out = check(&format!("{{ fr(0, {{ {a} }}), fr(5, {{ {b}, free = true }}), fr(10, {{ {a} }}) }}"), "{}");
		assert_eq!(out, Vec::<String>::new());
	}

	#[test]
	fn a_slow_return_to_a_is_not_a_flip() {
		let a = "arrow = { key = \"1:1\", x = 50, y = 90 }";
		let b = "arrow = { key = \"5:1\", x = 50, y = 60 }";
		let out = check(&format!("{{ fr(0, {{ {a} }}), fr(5, {{ {b} }}), fr(80, {{ {a} }}) }}"), "{}");
		assert_eq!(out, Vec::<String>::new());
	}

	#[test]
	fn a_line_held_for_a_second_with_the_strip_hidden_breaks_arrow_target_visible() {
		let frames = |strip: &str| (0..4).map(|i| format!("fr({}, {{ {HELD}, uiStrip = {strip} }})", i as f64 / 2.0)).collect::<Vec<_>>().join(", ");
		let out = check(&format!("{{ {} }}", frames("false")), "{}");
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("arrow-target-visible"), "{out:?}");
		assert_eq!(check(&format!("{{ {} }}", frames("true")), "{}"), Vec::<String>::new());
	}

	#[test]
	fn a_line_taken_while_dead_breaks_no_new_line_while_blocked_but_a_flight_does_not() {
		let frames =
			|blocked: &str| format!("{{ fr(0, {{ arrow = {{ key = \"1:1\", x = 50, y = 90 }}, blocked = {blocked} }}), fr(0.5, {{ {HELD}, strip = true, uiStrip = true, blocked = {blocked} }}) }}");
		let out = check(&frames("\"dead\""), "{}");
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("no-new-line-while-blocked"), "{out:?}");
		assert_eq!(check(&frames("\"flight\""), "{}"), Vec::<String>::new());
		assert_eq!(check(&frames("false"), "{}"), Vec::<String>::new());
	}

	#[test]
	fn a_held_line_the_list_calls_off_the_route_breaks_on_the_way_agrees() {
		let frame = |way: &str| format!("{{ fr(0, {{ held = {{ quest = 7, key = \"q7\", secs = 30, way = {way} }}, arrow = {{ key = \"5:1\", x = 50, y = 50 }}, strip = true, uiStrip = true }}) }}");
		let out = check(&frame("\"off\""), "{}");
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("on-the-way-agrees"), "{out:?}");
		assert_eq!(check(&frame("\"now\""), "{}"), Vec::<String>::new());
		assert_eq!(check(&frame("nil"), "{}"), Vec::<String>::new());
	}

	#[test]
	fn rows_out_of_walking_order_break_list_in_walking_order() {
		let frame = |rows: &str| format!("{{ fr(0, {{ arrow = {{ key = \"1:1\", x = 50, y = 50 }}, rows = {{ {rows} }} }}) }}");
		let row = |way: &str, leg: u32, held: bool| format!("{{ way = \"{way}\", leg = {leg}, held = {held} }}");
		let out = check(&frame(&[row("off", 0, false), row("now", 0, false)].join(", ")), "{}");
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("list-in-walking-order"), "{out:?}");
		let out = check(&frame(&[row("later", 2, false), row("later", 1, false)].join(", ")), "{}");
		assert!(out.len() == 1 && out[0].starts_with("list-in-walking-order"), "a later leg first: {out:?}");
		let good = [row("later", 0, true), row("now", 0, false), row("later", 1, false), row("later", 3, false), row("none", 0, false), row("off", 0, false)];
		assert_eq!(check(&frame(&good.join(", ")), "{}"), Vec::<String>::new());
	}

	#[test]
	fn a_held_line_not_first_in_the_list_breaks_arrow_line_is_a_row() {
		let frame = |rows: &str, way: &str| {
			format!("{{ fr(0, {{ held = {{ quest = 7, key = \"q7\", secs = 30, way = {way} }}, arrow = {{ key = \"5:1\", x = 50, y = 50 }}, strip = true, uiStrip = true, rows = {{ {rows} }} }}) }}")
		};
		let (held, other) = ("{ way = \"now\", leg = 0, held = true }", "{ way = \"now\", leg = 0, held = false }");
		let out = check(&frame(&format!("{other}, {held}"), "\"now\""), "{}");
		assert!(out.iter().any(|o| o.starts_with("arrow-line-is-a-row")), "{out:?}");
		let out = check(&frame(other, "\"now\""), "{}");
		assert!(out.len() == 1 && out[0].starts_with("arrow-line-is-a-row"), "the held line missing from the list: {out:?}");
		assert_eq!(check(&frame(&format!("{held}, {other}"), "\"now\""), "{}"), Vec::<String>::new());
		assert_eq!(check(&frame(other, "nil"), "{}"), Vec::<String>::new(), "a held line from another planner is no row of the list");
	}

	#[test]
	fn a_skipped_line_held_again_breaks_skipped_line_stays_gone() {
		let out = check(&format!("{{ fr(5, {{ {HELD}, strip = true, uiStrip = true }}) }}"), "{ skipped = { [7] = 2 } }");
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("skipped-line-stays-gone"), "{out:?}");
	}
}

// The evening of the strip bug (the Route now strip vanished near an objective): the arrow takes the vermin, the player
// reaches their camp and works its far side, 90 yd west of the camp's centre. That is still the objective's ground: the
// arrow must keep the line, and the strip must stay, until the work is done.
const WORK_THE_FAR_SIDE: &str = r#"{ { at = 1, when = "near-held", kind = "wander", x = 49.6, y = 70, secs = 25 } }"#;

#[test]
fn working_the_far_side_of_a_camp_keeps_the_line_and_the_strip() {
	for (mode, setup) in [("Autopilot off", ""), ("Autopilot's hands off", HANDS_OFF)] {
		let p = played(&camp_guide(), &format!("{TAKE_DETOURS}\n{setup}"), &format!("events = {WORK_THE_FAR_SIDE}"), 200);
		assert!(p.stats["held"].as_u64().unwrap() > 0, "{mode}: the arrow never took the line: {}", p.stats);
		assert!(p.broke.is_empty(), "{mode}:\n{}", p.broke.join("\n"));
		// The On the way list measures the held line with the arrow's own rule: on the way now.
		assert!(p.stats["ways"]["now"].as_u64().unwrap_or(0) > 0, "{mode}: the list never said the held line is on the way: {}", p.stats);
	}
}

// The evening of the Barrens report: the step reorder shows the vermin step first, the player gets to its first goal and
// then works its other goal 90 yd east. That is the step's ground: the reorder must keep the step (it handed it back as
// a walk away, measured to the first goal's point, and it rested for minutes).
#[test]
fn working_another_goal_of_the_step_the_reorder_shows_keeps_the_step() {
	let events = r#"{ { at = 1, when = "reorder-shown", kind = "wander", x = 50.6, y = 70, secs = 25 } }"#;
	let p = played(&reorder_guide(), REORDER_ON, &format!("events = {events}"), 200);
	assert!(p.stats["reorder"].as_u64().unwrap_or(0) > 0, "the reorder never showed a step: {}", p.stats);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
}

// A line the arrow takes that adds under Detour.MIN_SECS (3 s) has no strip today, so the window does not say where the
// arrow leads. The rule `arrow-target-visible` (pending in tests/lua/scenario_rules.lua) holds the promise; the fix
// removes the `pending` of the rule and the `ignore` here.
#[test]
fn a_line_on_the_way_is_in_the_strip_too() {
	for (mode, setup) in [("Autopilot off", ""), ("Autopilot's hands off", HANDS_OFF)] {
		let p = played(&on_the_way_guide(), setup, r#"events = {}, rules = { "arrow-target-visible" }"#, 240);
		assert!(p.stats["held"].as_u64().unwrap() > 0, "{mode}: the arrow never took the line: {}", p.stats);
		assert!(p.broke.is_empty(), "{mode}:\n{}", p.broke.join("\n"));
	}
}

// The same evenings in each mode. Autopilot's whole mode (its levers: the live order and the step reorder) leads the
// vermin as a step of its own order, so the arrow holds no line there: the rules still hold, and the vermin are done.
#[test]
fn each_mode_plays_the_camp_evening_without_breaking_a_rule() {
	let modes = [("off", ""), ("hands off", HANDS_OFF), ("Autopilot", AUTOPILOT_ON)];
	for (mode, setup) in modes {
		let p = played(&camp_guide(), &format!("{TAKE_DETOURS}\n{setup}"), &format!("events = {WORK_THE_FAR_SIDE}"), 240);
		assert!(p.broke.is_empty(), "{mode}:\n{}", p.broke.join("\n"));
		assert_eq!(p.stats["closed"], json!([7, 33]), "{mode}: both quests end: {}", p.stats);
	}
}

#[test]
fn a_fight_a_death_and_a_flight_at_the_line_break_no_rule_in_any_mode() {
	let events = r#"{
		{ at = 1, when = "near-held", kind = "fight", radius = 30, secs = 12 },
		{ at = 60, kind = "die" }, { at = 75, kind = "revive" },
		{ at = 90, kind = "fly", x = 52, y = 40, secs = 20 },
	}"#;
	for (mode, setup) in [("off", ""), ("hands off", HANDS_OFF), ("Autopilot", AUTOPILOT_ON)] {
		let p = played(&camp_guide(), &format!("{TAKE_DETOURS}\n{setup}"), &format!("events = {events}"), 300);
		assert!(p.broke.is_empty(), "{mode}:\n{}", p.broke.join("\n"));
	}
}

// Skip on the strip: the line is put away for good (Autopilot's Skip) and the arrow never takes it again.
#[test]
fn a_skipped_line_is_not_taken_again_however_the_evening_goes() {
	let events = r#"{
		{ at = 1, when = "near-held", kind = "skip" },
		{ at = 40, kind = "wander", x = 47.6, y = 40, secs = 30 },
		{ at = 90, kind = "wander", x = 52.6, y = 70, secs = 30 },
	}"#;
	let p = played(&off_the_way_guide(), &format!("{TAKE_DETOURS}\n{HANDS_OFF}"), &format!("events = {events}"), 200);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
}
