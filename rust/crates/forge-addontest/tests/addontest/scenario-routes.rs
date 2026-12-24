//! Scenarios of play against the route code (forge_addontest::scenario): a simulated player follows the arrow while
//! a list of timed events happens (a fight, a death, a flight, quest progress, a setting flipped, a click on Skip),
//! and the rules of tests/lua/scenario_rules.lua are checked on every frame. Each test names the evening it plays;
//! a fault prints the rule, the second and the frames around it.

use forge_addontest::scenario::{
	camp_guide, check, check_rules, off_the_way_guide, on_the_way_guide, play, played, reorder_guide, reorder_line_guide, scale, seeds, wide_camp_guide, Hunt, AUTOPILOT_ON, HANDS_OFF,
	REORDER_AND_LINES, REORDER_ON, TAKE_DETOURS,
};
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

// Seeds 54 and 75 of the random evenings: a click on Skip while the player is on a flight. The flight hides the arrow's
// frame, so its body keeps the pink of the line it led to until the landing. That is nothing on screen: the rule
// arrow-colour-follows-owner judged the hidden body and broke on both seeds.
#[test]
fn a_skip_on_a_flight_leaves_the_hidden_arrows_colour_to_the_landing() {
	let mut hunt = Hunt::default();
	for seed in [54, 75] {
		let p = played(&off_the_way_guide(), TAKE_DETOURS, &format!("events = SCN.fuzz({seed}, {{ count = 8, seconds = 200 }}), seed = {seed}"), 240);
		hunt.seed(&format!("seed {seed}"), &p.broke);
	}
	hunt.finish();
}

// The player's own acts and a new zone: Next and Prev look at a step, a zone places the guide again. The look stays (rule
// picked-step-holds), no planner turns the arrow back and forth, and the other rules hold, on the step reorder's evening.
#[test]
fn random_evenings_with_step_looks_and_new_zones_break_no_rule() {
	let mut hunt = Hunt::default();
	for seed in seeds(24) {
		let (count, secs) = (scale(10), scale(240));
		let kinds = r#"{ "next", "prev", "zone", "zone", "stand", "fight", "skip" }"#;
		let p = played(&reorder_line_guide(), REORDER_AND_LINES, &format!("events = SCN.fuzz({seed}, {{ count = {count}, seconds = {secs}, kinds = {kinds} }}), seed = {seed}"), secs + 40);
		hunt.seed(&format!("seed {seed}"), &p.broke);
	}
	hunt.finish();
}

// A Next click and a new zone in the same poll. The zone's placement kept the step the reorder's record said it showed and
// dropped the step the player had just looked at (the record learns of a look at its next poll): the look was lost and the
// reorder's step came on screen. The placement keeps the step on screen, the player's own look first (Own.resetView). This
// is the start of seed 28 of the long set (SCENARIO_SCALE 3).
#[test]
fn a_next_and_a_new_zone_in_the_same_poll_keep_the_players_look() {
	let events = r#"{
		{ at = 2, kind = "zone" },
		{ at = 48, kind = "next" },
		{ at = 48, kind = "zone" },
	}"#;
	let p = played(&reorder_line_guide(), REORDER_AND_LINES, &format!("events = {events}, seed = 28"), 80);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
}

// The arrow holds a work line, a fight stops its polls, and the guide reaches the line's step in that time. The first poll
// after the fight hands the line to the guide, whose arrow leads to the same place: that is no release the rule
// no-release-at-target counts (the line is a stop of the step on screen). This is seed 755 of the long set (SCENARIO_SCALE 3).
#[test]
fn a_held_line_whose_step_the_guide_reaches_in_a_fight_goes_to_the_guide_quietly() {
	let kinds = r#"{ "next", "prev", "zone", "zone", "stand", "fight", "skip" }"#;
	let p = played(&reorder_line_guide(), REORDER_AND_LINES, &format!("events = SCN.fuzz(755, {{ count = 30, seconds = 720, kinds = {kinds} }}), seed = 755"), 120);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
}

// The arrow holds a work line, then the guide's next stops come to include that same line (the reorder shows its step). A
// stop the guide owns never starts a path, so it has no score; that was read as a detour over the seconds limit and the
// arrow let go 53 yd from the camp while the player fought in it. The line stays while its leg fits. This is seed 514 of
// the long set (SCENARIO_SCALE 2): the fault broke at 145 s of its evening.
#[test]
fn a_held_line_the_guide_owns_too_stays_while_its_leg_fits() {
	let (count, secs) = (20, 480);
	let kinds = r#"{ "next", "prev", "zone", "zone", "stand", "fight", "skip" }"#;
	let p = played(&reorder_line_guide(), REORDER_AND_LINES, &format!("events = SCN.fuzz(514, {{ count = {count}, seconds = {secs}, kinds = {kinds} }}), seed = 514"), 200);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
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
	use super::{check, check_rules};

	const HELD: &str = "held = { quest = 7, key = \"q7\", secs = 30 }, arrow = { key = \"5:1\", x = 50, y = 50 }";
	const GONE: &str = "arrow = { key = \"1:1\", x = 50, y = 70 }";

	// The line held for 4 s with the strip up, then let go.
	fn released(player_y: &str, state: &str) -> Vec<String> {
		check(
			&format!(
				"{{ fr(0, {{ y = {player_y}, step = 1, uiStrip = true, {HELD} }}), fr(4, {{ y = {player_y}, step = 1, uiStrip = true, {HELD} }}), fr(4.5, {{ y = {player_y}, step = 1, {GONE} }}) }}"
			),
			state,
		)
	}

	// The line taken with the step reorder's step 2 on screen and the live step 1, held `secs`, then let go with the live
	// step `live` and step 1 on screen (the reorder handed its step back): Thunder Bluff, 2026-12-02.
	fn quick(live: u32, secs: f64) -> Vec<String> {
		let at = |t: f64, step: u32, live: u32, what: &str| format!("fr({t}, {{ y = 70, step = {step}, live = {live}, {what} }})");
		let frames = [at(0.0, 2, 1, HELD), at(secs, 2, 1, HELD), at(secs + 0.5, 1, live, GONE)].join(", ");
		check_rules(&format!("{{ {frames} }}"), "{}", r#"{ "no-quick-line-release" }"#)
	}

	#[test]
	fn a_line_let_go_a_second_after_it_was_taken_with_the_live_step_the_same_breaks_no_quick_line_release() {
		let out = quick(1, 0.5);
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("no-quick-line-release: the arrow let go of q7 1 s after it took it"), "{out:?}");
		// The guide's live step moved on, or the line was held a while: no fault.
		assert_eq!(quick(2, 0.5), Vec::<String>::new());
		assert_eq!(quick(1, 4.0), Vec::<String>::new());
	}

	// The player clicked the guide's goal at second 0 with quest 7's line held; frame at 5 s holds quest `held` on live step `live`.
	fn clicked(held: u32, live: u32) -> Vec<String> {
		let frames = format!(
			"{{ fr(0, {{ y = 70, live = 1, held = {{ quest = 7, key = \"q7\", secs = 3 }} }}), fr(5, {{ y = 70, live = {live}, held = {{ quest = {held}, key = \"q{held}\", secs = 1 }} }}) }}"
		);
		check_rules(&frames, "{ clicked = { t = 0, quest = 7, step = 1 } }", r#"{ "click-holds" }"#)
	}

	#[test]
	fn the_arrow_taking_the_clicked_off_line_again_on_the_same_live_step_breaks_click_holds() {
		let out = clicked(7, 1);
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("click-holds: the arrow took quest 7 again 5 s after the player clicked the guide's goal"), "{out:?}");
		// Another quest's line, or the live step moved on: no fault.
		assert_eq!(clicked(33, 1), Vec::<String>::new());
		assert_eq!(clicked(7, 2), Vec::<String>::new());
	}

	// The player looked at step 3 (the live step is 1) at second 0; the frame at 10 s shows step `shown` with live step `live`.
	fn looked(shown: u32, live: u32, secs: u32) -> Vec<String> {
		let frames = format!("{{ fr(0, {{ step = 3, live = 1 }}), fr({secs}, {{ step = {shown}, live = {live} }}) }}");
		check_rules(&frames, "{ picked = { t = 0, step = 3, live = 1, closed = true } }", r#"{ "picked-step-holds" }"#)
	}

	#[test]
	fn a_looked_at_step_replaced_on_the_same_live_step_breaks_picked_step_holds() {
		let out = looked(1, 1, 10);
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("picked-step-holds: the player looked at step 3 (the live step is 1) and 10 s later step 1 was on screen"), "{out:?}");
		// The look stays, the live step moved on, or two minutes passed: no fault.
		assert_eq!(looked(3, 1, 10), Vec::<String>::new());
		assert_eq!(looked(1, 2, 10), Vec::<String>::new());
		assert_eq!(looked(1, 1, 130), Vec::<String>::new());
	}

	// The step reorder holds the arrow and a trip asks `n` times in a row.
	fn storm(n: u32) -> Vec<String> {
		let frames = format!(
			r#"(function()
				local C = HopHopQuest.Course
				C.Move("reorder", "view", 2, "showing the step that walks least", function() end, function() return true end)
				for _ = 1, {n} do C.Move("trip", "trip", {{ name = "Inn" }}, "a trip", function() end) end
				return {{ fr(0, {{}}), fr(0.5, {{}}) }}
			end)()"#
		);
		check_rules(&frames, "{}", r#"{ "no-refusal-storm" }"#)
	}

	#[test]
	fn a_planner_refused_three_times_in_ten_seconds_breaks_no_refusal_storm() {
		let out = storm(3);
		assert_eq!(out, vec!["no-refusal-storm: the Course refused trip by reorder three times in 10 s".to_string()]);
		assert_eq!(storm(2), Vec::<String>::new());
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
		assert_eq!(released("50.5", "{ closed = { [7] = 4.2 } }"), Vec::<String>::new());
		assert_eq!(released("50.5", "{ skipped = { [7] = 4.2 } }"), Vec::<String>::new());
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

	// The arrow's body colour as the frame read it off the arrow's texture (arrowPink), with the switches on (cues).
	fn pink(pink: bool, owner: &str) -> Vec<String> {
		let one = |i: u32| format!("fr({}, {{ {HELD}, strip = true, uiStrip = true, cues = true, arrowShown = true, arrowPink = {pink}, {owner} }})", f64::from(i) / 2.0);
		check_rules(&format!("{{ {} }}", (0..4).map(one).collect::<Vec<_>>().join(", ")), "{}", r#"{ "arrow-colour-follows-owner" }"#)
	}

	#[test]
	fn an_arrow_not_pink_on_a_line_breaks_arrow_colour_follows_owner_and_a_pink_one_does_not() {
		let out = pink(false, "navHold = false");
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("arrow-colour-follows-owner: the arrow leads to q7") && out[0].ends_with("and is not pink"), "{out:?}");
		assert_eq!(pink(true, "navHold = false"), Vec::<String>::new());
	}

	#[test]
	fn a_pink_arrow_on_a_corpse_run_or_a_point_set_by_hand_breaks_arrow_colour_follows_owner() {
		for (owner, words) in [("navHold = true", "a corpse run"), ("navPoint = true", "a point set by hand or a trip")] {
			let out = pink(true, owner);
			assert_eq!(out.len(), 1, "{owner}: {out:?}");
			assert!(out[0].ends_with(&format!("the arrow is pink while it leads to {words}")), "{out:?}");
			assert_eq!(pink(false, owner), Vec::<String>::new(), "{owner}");
		}
	}

	// The colours of the map as the frame read them off the pins and the route line (hereAreasKind, areasKind, walkPink), with
	// the cues on. Three frames of the same fault break the rule (a change of owner shows a moment later).
	fn areas(fields: &str) -> Vec<String> {
		let one = |i: u32| format!("fr({}, {{ {HELD}, cues = true, colourLine = true, {fields} }})", f64::from(i) / 2.0);
		check_rules(&format!("{{ {} }}", (0..4).map(one).collect::<Vec<_>>().join(", ")), "{}", r#"{ "on-the-way-areas-are-pink" }"#)
	}

	#[test]
	fn an_on_the_way_area_drawn_in_the_main_routes_colour_breaks_on_the_way_areas_are_pink_and_a_pink_one_does_not() {
		let out = areas("hereAreasKind = \"arrow\"");
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("on-the-way-areas-are-pink: an On the way area is drawn in the main route's colour, not pink"), "{out:?}");
		assert_eq!(areas("hereAreasKind = \"pink\", areasKind = \"pink\", walkPink = true"), Vec::<String>::new());
	}

	#[test]
	fn the_arrows_line_not_pink_and_the_guides_goal_pink_break_on_the_way_areas_are_pink() {
		let out = areas("areasKind = \"arrow\"");
		assert!(out.len() == 1 && out[0].ends_with("the area of the On the way line the arrow is on is not pink"), "{out:?}");
		let one = |i: u32| format!("fr({}, {{ {HELD}, cues = true, colourLine = false, areasKind = \"pink\" }})", f64::from(i) / 2.0);
		let out = check_rules(&format!("{{ {} }}", (0..4).map(one).collect::<Vec<_>>().join(", ")), "{}", r#"{ "on-the-way-areas-are-pink" }"#);
		assert!(out.len() == 1 && out[0].ends_with("the area of the guide's goal is pink"), "{out:?}");
	}

	#[test]
	fn a_dotted_line_not_following_the_arrow_breaks_on_the_way_areas_are_pink_unless_the_player_chose_the_colour() {
		let out = areas("walkPink = false");
		assert!(out.len() == 1 && out[0].ends_with("the dotted line is not pink while the arrow is on an On the way line"), "{out:?}");
		assert_eq!(areas("walkPink = false, ownWalkColour = true"), Vec::<String>::new());
		assert_eq!(areas("walkPink = true"), Vec::<String>::new());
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

	// With Autopilot on, a quest no guide of the route plans gets no line (the Desolace report of 2026-12-05).
	#[test]
	fn a_line_of_a_quest_no_guide_plans_breaks_off_guide_pick_ignored() {
		let frame = |shown: &str| format!("{{ fr(0, {{ arrow = {{ key = \"1:1\", x = 50, y = 90 }}, ignoredShown = {shown} }}) }}");
		let out = check(&frame("{ \"5386\" }"), "{}");
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("off-guide-pick-ignored: a line of a quest no guide of the route plans is on the list: 5386"), "{out:?}");
		assert_eq!(check(&frame("{}"), "{}"), Vec::<String>::new());
	}

	// An accept a group question holds is refused with the question named (the Razorfen Downs report of 2026-12-15).
	#[test]
	fn an_accept_held_by_a_question_refused_for_another_reason_breaks_accept_names_held_question() {
		let frame = |blamed: &str| format!("{{ fr(0, {{ arrow = {{ key = \"1:1\", x = 50, y = 90 }}, heldBlamed = {blamed} }}) }}");
		let out = check(&frame("{ \"6626 (no accept here after step 2)\" }"), "{}");
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("accept-names-held-question: auto-accept left an accept held by a question and gave another reason: 6626"), "{out:?}");
		assert_eq!(check(&frame("{}"), "{}"), Vec::<String>::new());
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

	// Work whose nearest camp adds a few yards to the walk is on the way, whoever owns the guide's stop for it (the Thousand
	// Needles report of 2026-12-04). Far work, and work the list does not call off the route, is not.
	#[test]
	fn near_work_the_list_calls_off_the_route_breaks_work_on_the_way_is_not_off() {
		let frame = |way: &str, extra: u32| {
			format!("{{ fr(0, {{ arrow = {{ key = \"1:1\", x = 50, y = 90 }}, ways = {{ [\"1175:18:1:work\"] = \"{way}\" }}, onTheWay = {{ [\"1175:18:1:work\"] = {extra} }} }}) }}")
		};
		let out = check(&frame("off", 3), "{}");
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("work-on-the-way-is-not-off"), "{out:?}");
		assert_eq!(check(&frame("now", 3), "{}"), Vec::<String>::new());
		assert_eq!(check(&frame("off", 300), "{}"), Vec::<String>::new(), "a camp far off the way is off the route");
	}

	// A line at the seconds limit's edge: on the way, off the route, on the way again in 10 s while the player follows the
	// arrow (the Barrens report of 2026-12-03). A line that stays off, or one the player walked off and back to, is not.
	fn ways(seq: &[&str], free: bool) -> Vec<String> {
		let frames = seq
			.iter()
			.enumerate()
			.map(|(i, w)| format!("fr({}, {{ arrow = {{ key = \"1:1\", x = 50, y = 90 }}, live = 1, free = {}, ways = {{ [\"821:-4:work\"] = \"{w}\" }} }})", i * 5, free && i == 1))
			.collect::<Vec<_>>()
			.join(", ");
		check(&format!("{{ {frames} }}"), "{}")
	}

	#[test]
	fn a_line_that_goes_on_off_and_on_the_way_within_thirty_seconds_breaks_way_holds() {
		let out = ways(&["now", "off", "now"], false);
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("way-holds"), "{out:?}");
		assert_eq!(ways(&["now", "off", "off"], false), Vec::<String>::new());
		assert_eq!(ways(&["off", "now", "now"], false), Vec::<String>::new());
		assert_eq!(ways(&["now", "off", "now"], true), Vec::<String>::new(), "the player walked off in between");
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
	fn a_row_saying_now_while_the_arrow_does_not_hold_it_breaks_row_verdict_agrees() {
		let frame = |rows: &str| format!("{{ fr(0, {{ arrow = {{ key = \"1:1\", x = 50, y = 50 }}, rows = {{ {rows} }} }}) }}");
		let row = |way: &str, held: bool, verdict: &str| format!("{{ way = \"{way}\", leg = 0, held = {held}, verdict = \"{verdict}\" }}");
		let out = check(&frame(&row("now", false, "now")), "{}");
		assert!(out.len() == 1 && out[0].starts_with("row-verdict-agrees"), "{out:?}");
		let out = check(&frame(&row("later", false, "pass")), "{}");
		assert!(out.len() == 1 && out[0].starts_with("row-verdict-agrees"), "a later leg is not a pass: {out:?}");
		let good = [row("now", true, "now"), row("now", false, "pass"), row("later", false, "later"), row("none", false, "none"), row("off", false, "off")];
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
	fn the_strip_and_the_list_both_naming_the_held_line_breaks_one_place_per_line() {
		let frame = |strip: &str, list: &str| {
			let one = |i: u32| format!("fr({}, {{ {HELD}, strip = true, uiStrip = {strip}, uiListHeld = {list} }})", f64::from(i) / 2.0);
			format!("{{ {} }}", (0..4).map(one).collect::<Vec<_>>().join(", "))
		};
		let out = check(&frame("true", "true"), "{}");
		assert!(!out.is_empty() && out.iter().all(|o| o.starts_with("one-place-per-line")), "{out:?}");
		assert_eq!(check(&frame("true", "false"), "{}"), Vec::<String>::new());
		assert_eq!(check(&frame("false", "true"), "{}"), Vec::<String>::new(), "the list's row names the line: arrow-target-visible holds");
		assert!(check(&frame("false", "false"), "{}").iter().any(|o| o.starts_with("arrow-target-visible")), "nothing names the line");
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

// The Thousand Needles report of 2026-12-03: at the default 15 s the arrow takes the line of a wide camp whose edge is
// 30 yd off the way (its centre is 150 yd off), and the player works the camp 100 yd west of its centre. The arrow keeps
// the line the whole time (no-release-at-target, no-flip-flop). Measured to the centre, it never took it.
const WORK_THE_WIDE_CAMP: &str = r#"{ { at = 1, when = "near-held", kind = "wander", x = 49.3, y = 70, secs = 40 } }"#;
const DEFAULT_LIMIT: &str = r#"HopHopQuest.Set("behavior.whileHereAimSeconds", 15); stub.advance(0.6)"#;

#[test]
fn working_the_edge_of_a_wide_camp_keeps_the_line() {
	for (mode, setup) in [("Autopilot off", ""), ("Autopilot's hands off", HANDS_OFF)] {
		let p = played(&wide_camp_guide(), &format!("{DEFAULT_LIMIT}\n{setup}"), &format!("events = {WORK_THE_WIDE_CAMP}"), 200);
		assert!(p.stats["held"].as_u64().unwrap() > 0, "{mode}: the arrow never took the line: {}", p.stats);
		assert!(p.broke.is_empty(), "{mode}:\n{}", p.broke.join("\n"));
	}
}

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

// The report of 2026-12-08 (Desolace, build 96e5f0cce4): the reorder showed the satyr step, the player pressed back to the live
// step by hand and worked the satyrs anyway. The reorder rests that step, and the arrow never starts a path to a stop the
// reorder owns, so no planner led the satyrs: the arrow went to the guide's far goal between kills, for 92 s at the last one
// (rule reorder-owns-only-what-it-shows). Both quests are in the log, the vermin started.
#[test]
fn work_at_hand_of_a_step_the_player_went_back_from_is_led_by_the_arrow() {
	let setup = format!(
		"{}\n{}",
		r#"stub.world.onQuest(33, { { required = 8, fulfilled = 0 } }, "Wolves")
stub.world.onQuest(7, { { required = 10, fulfilled = 1 }, { required = 10, fulfilled = 0 } }, "Vermin"); stub.fire("QUEST_LOG_UPDATE")"#,
		REORDER_AND_LINES.lines().last().unwrap()
	);
	let events = r#"{ { at = 1, when = "reorder-shown", kind = "prev" } }"#;
	let p = played(&reorder_guide(), &setup, &format!("events = {events}"), 200);
	assert!(p.stats["reorder"].as_u64().unwrap_or(0) > 0, "the reorder never showed a step: {}", p.stats);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
	assert!(p.stats["held"].as_u64().unwrap_or(0) > 0, "the arrow never took a line of the vermin: {}", p.stats);
	assert_eq!(p.stats["closed"], json!([7, 33]), "{}", p.stats);
	assert_eq!(p.stats["handRest"], json!(true), "the look back rested the step as the player's word: {}", p.stats);
}

// A walk away is not the player's word: the reorder rests the step it showed, and the arrow does not take lines of it as
// loose work (Own.orderLetGo), so a player who leaves the ground is not led back.
#[test]
fn a_walk_away_from_the_shown_step_is_not_a_look_back() {
	let events = r#"{ { at = 1, when = "reorder-shown", kind = "wander", x = 47.6, y = 85, secs = 30 } }"#;
	let p = played(&reorder_guide(), REORDER_ON, &format!("events = {events}"), 120);
	assert!(p.stats["reorder"].as_u64().unwrap_or(0) > 0, "the reorder never showed a step: {}", p.stats);
	assert!(p.stats.get("handRest").is_none(), "a walk away rested the step as a look back: {}", p.stats);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
}

// The report of 2026-12-05 (Desolace): the reorder showed a later step, a zone event placed the guide again and the window
// went back to the live step while the reorder still said it showed the later one (rule reorder-view-holds). A quest
// event first, so the guide counts as played on since it was placed (Own.placementStale).
#[test]
fn a_zone_event_while_the_reorder_shows_a_step_keeps_the_step() {
	let events = r#"{ { at = 1, when = "reorder-shown", kind = "call", fn = function() stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6); stub.fire("ZONE_CHANGED_NEW_AREA") end } }"#;
	let p = played(&reorder_guide(), REORDER_ON, &format!("events = {events}"), 200);
	assert!(p.stats["reorder"].as_u64().unwrap_or(0) > 0, "the reorder never showed a step: {}", p.stats);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
}

// The evening of the Thunder Bluff report (2026-12-02): the reorder shows the vermin, and a line of a later step lies on
// the way there. The arrow takes the line and the step stays shown (the line rides on it). Before, the Course refused the
// line at every poll while the reorder held the step (no-refusal-storm), and a line taken in the poll the reorder moved
// its step was let go a second later (no-quick-line-release). With a fight and a walk of the player's own, too.
#[test]
fn a_line_on_the_way_to_the_step_the_reorder_shows_is_taken_and_the_step_stays() {
	let calm = played(&reorder_line_guide(), REORDER_AND_LINES, "events = {}", 300);
	assert!(calm.broke.is_empty(), "{}", calm.broke.join("\n"));
	assert!(calm.stats["held"].as_u64().unwrap_or(0) > 0, "the arrow never took the line: {}", calm.stats);
	assert!(calm.stats["reorder"].as_u64().unwrap_or(0) > 0, "the reorder never showed a step: {}", calm.stats);
	assert_eq!(calm.stats["closed"], json!([60, 7, 33]), "{}", calm.stats);
	let events = r#"{ { at = 5, kind = "wander", x = 52, y = 47, secs = 15 }, { at = 40, kind = "fight", radius = 20, secs = 8 } }"#;
	let busy = played(&reorder_line_guide(), REORDER_AND_LINES, &format!("events = {events}"), 300);
	assert!(busy.broke.is_empty(), "{}", busy.broke.join("\n"));
}

// A line the arrow takes of any size has a strip, so the window always says where the arrow leads. The rule
// `arrow-target-visible` (tests/lua/scenario_rules.lua) holds the promise.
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

// The player clicks the goal the guide's arrow leads to while the arrow holds a line it took (the report of 2026-12-03: three
// clicks on the prowlers, each answered by the arrow taking the kidney row again). The line stays off for the rest of the
// step (rule click-holds), and the evening plays on.
#[test]
fn a_click_on_the_guides_goal_while_a_line_is_held_keeps_the_line_off_for_the_step() {
	let events = r#"{
		{ at = 1, when = "near-held", kind = "click" },
	}"#;
	let p = played(&off_the_way_guide(), TAKE_DETOURS, &format!("events = {events}"), 120);
	assert_eq!(p.stats["clicked"], json!(true), "the click happened while a line was held: {}", p.stats);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
}
