//! Scenarios of Free mode (addon/HopHopQuest_FreeMode; forge_addontest::scenario): the character's own quest log as a
//! guide, in the nearest, the most XP a minute or the balanced order (Free.SetPick; the balanced order is not in the
//! settings list, /hophopquest free balanced sets it). A simulated player does the work of the quest the arrow names
//! and turns it in, while the player pins a quest, leaves one out, takes another or walks off, and the rules of
//! tests/lua/scenario_rules.lua check every frame.

use forge_addontest::scenario::{played_in, scale, seeds, Hunt, Scene};
use serde_json::json;

// The simulated player stays on one map, and with a far quest left Free mode's zone hint (free.hints) leads to another
// zone: the tests that count every hand-in switch the hint off. The random evenings leave it on.
const ONE_MAP: &str = r#"HopHopQuest.Set("free.hints", false)"#;

fn setup(pick: &str, quests: &str, extra: &str) -> String {
	format!("HopHopQuest.Set(\"free.pick\", \"{pick}\")\ntake({quests})\nassert(F.Start())\nstub.advance(1)\n{extra}")
}

#[test]
fn the_player_works_the_quests_of_the_log_in_either_order_and_breaks_no_rule() {
	for pick in ["near", "xp", "balanced"] {
		let p = played_in(&Scene::free(), &setup(pick, "7001, 7002, 7003", ONE_MAP), "events = {}, byQuest = true", 1500);
		assert!(p.broke.is_empty(), "{pick}:\n{}", p.broke.join("\n"));
		assert!(p.stats["freeMode"].as_u64().unwrap() > 0, "{pick}: Free mode never led the arrow: {}", p.stats);
		assert_eq!(p.stats["closed"].as_array().map(|a| a.len()), Some(3), "{pick}: the three quests were handed in: {}", p.stats);
	}
}

#[test]
fn a_pinned_quest_is_led_to_first_and_a_left_out_one_never() {
	for pick in ["near", "xp", "balanced"] {
		let pinned = played_in(&Scene::free(), &setup(pick, "7001, 7002, 7003", &format!("{ONE_MAP}\nF.Pin(7003, true); stub.advance(1)")), "events = {}, byQuest = true", 1500);
		assert!(pinned.broke.is_empty(), "{pick}: {}", pinned.broke.join("\n"));
		// The first quest handed in is the pinned one.
		assert_eq!(pinned.stats["closed"].as_array().unwrap().first(), Some(&json!(7003)), "{pick}: {}", pinned.stats);
		let out = played_in(&Scene::free(), &setup(pick, "7001, 7002, 7003", &format!("{ONE_MAP}\nF.LeaveOut(7001, true); stub.advance(1)")), "events = {}, byQuest = true", 1500);
		assert!(out.broke.is_empty(), "{pick}: {}", out.broke.join("\n"));
		let mut done: Vec<u64> = out.stats["closed"].as_array().unwrap().iter().map(|q| q.as_u64().unwrap()).collect();
		done.sort();
		assert_eq!(done, vec![7002, 7003], "{pick}: {}", out.stats);
	}
}

// A log that already holds six quests when Free mode starts, in the balanced order: every quest is led to and handed in,
// and the same evening played twice gives the same route (a tie goes by quest id, never by chance).
#[test]
fn a_log_of_six_quests_is_worked_in_the_balanced_order_the_same_way_twice() {
	let play = || played_in(&Scene::free(), &setup("balanced", "7001, 7002, 7003, 7005, 7006, 7007", ONE_MAP), "events = {}, byQuest = true", 3000);
	let (a, b) = (play(), play());
	assert!(a.broke.is_empty(), "{}", a.broke.join("\n"));
	assert_eq!(a.stats["closed"].as_array().map(|c| c.len()), Some(6), "{}", a.stats);
	assert_eq!(a.stats["places"], b.stats["places"], "the arrow's places differ between two plays");
	assert_eq!(a.stats["closed"], b.stats["closed"], "the order of hand-ins differs between two plays");
}

// Quests 7001 and 7007 share one place (Ridge Gnoll). A pin on 7007 puts its goal at the step and place that 7001 held,
// so the arrow keeps its step, goal and place and changes only its quest. The arrow and its log must say 7007.
#[test]
fn a_pin_on_a_quest_at_the_same_place_moves_the_arrows_quest_and_the_arrow_log() {
	let events = r#"{
		{ at = 2, kind = "call", name = "take 7007", acts = true, fn = function() take(7007) end },
		{ at = 4, kind = "call", name = "pin 7007", acts = true, fn = function() F.Pin(7007, true) end },
		{ at = 12, kind = "call", name = "look at the log", fn = function()
			local wp, entries = E.GetWaypoint(), HopHopQuest.Nav.ArrowLog.Entries()
			assert(wp.quest == 7007, "the arrow names quest " .. tostring(wp.quest))
			assert(entries[#entries].quest == 7007, "the arrow log names quest " .. tostring(entries[#entries].quest))
		end },
	}"#;
	let p = played_in(&Scene::free(), &setup("near", "7001, 7002", ONE_MAP), &format!("events = {events}"), 20);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
}

// The walk of the random evenings 71, 124, 629, 633 and 636 (balanced): Lurkers in the Marsh is finished and first, its
// hand-in at Marshal Hale; Rat Problem comes into the log, its rats 14 s short of Hale on the way. Balanced charged the
// hand-in for leaving the rats while only they were within 45 s of the player, and nothing once Hale was too, so the
// arrow went hand-in, rats, hand-in in 12 s (no-flip-flop). The rats are beside the stop, not left (Order.lua `beside`).
const PAST_THE_RATS: &str = r#"HopHopQuest.Set("free.pick", "balanced")
HopHopQuest.Set("free.hints", false)
stub.world.moveTo(9001, 33, 34)
take(7003)
stub.world.finish(7003)
stub.fire("QUEST_LOG_UPDATE")
assert(F.Start())
stub.advance(1)
take(7006)
"#;

#[test]
fn a_hand_in_just_past_an_open_quest_keeps_the_arrow_on_the_way_there() {
	let p = played_in(&Scene::free(), PAST_THE_RATS, "events = {}, byQuest = true", 400);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
	assert_eq!(p.stats["closed"].as_array().map(|a| a.len()), Some(2), "both quests were handed in: {}", p.stats);
	assert_eq!(p.stats["closed"].as_array().unwrap().first(), Some(&json!(7003)), "the hand-in the arrow set out for came first: {}", p.stats);
}

// The same walk with the old cost back (`beside` below zero), so the score steps twice within 12 s. The turn rule
// (Turn.lua) keeps the one turn: the arrow goes to the rats and stays there until their work is done.
#[test]
fn a_score_that_steps_twice_on_one_walk_turns_the_arrow_once() {
	let setup = format!("{PAST_THE_RATS}HopHopQuest.FreeOrder.BALANCED.beside = -1\n");
	let p = played_in(&Scene::free(), &setup, "events = {}, byQuest = true", 400);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
	assert_eq!(p.stats["closed"].as_array().unwrap().first(), Some(&json!(7006)), "the rats the arrow turned to came first: {}", p.stats);
	let off = format!("{setup}HopHopQuest.FreeTurn.Barred = function() end\n");
	let was = played_in(&Scene::free(), &off, "events = {}, byQuest = true", 400);
	assert!(was.broke.iter().any(|b| b.starts_with("no-flip-flop")), "the case: without the rule the arrow went A, B, A: {:?}", was.broke);
}

// Random evenings: pins, left out quests, new quests from the board, a switch of the order, fights and walks, in each order.
#[test]
fn random_evenings_in_free_mode_break_no_rule() {
	let kinds = r#"{ "fight", "wander", "stand", "pin", "unpin", "leaveout", "take", "take", "pick" }"#;
	let mut hunt = Hunt::default();
	for pick in ["near", "xp", "balanced"] {
		for seed in seeds(10) {
			let (count, secs) = (scale(10), scale(400));
			let options = format!("events = SCN.fuzz({seed}, {{ count = {count}, seconds = {secs}, kinds = {kinds}, xlo = 20, xhi = 80, ylo = 20, yhi = 80 }}), byQuest = true, seed = {seed}");
			let p = played_in(&Scene::free(), &setup(pick, "7001, 7002", ""), &options, secs + 100);
			hunt.seed(&format!("{pick}, seed {seed}"), &p.broke);
		}
	}
	hunt.finish();
}

// The rules themselves, on frames made by hand.
mod rules {
	use forge_addontest::scenario::check;

	#[test]
	fn an_arrow_on_a_left_out_quest_breaks_free_leaves_out_quests() {
		let on = |out: &str| format!("{{ fr(0, {{ freeMode = true, freeOut = {{ {out} }}, arrow = {{ key = \"1:1\", x = 50, y = 50, quest = 7001, open = true }} }}) }}");
		let out = check(&on("[7001] = true"), "{}");
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("free-leaves-out-quests"), "{out:?}");
		assert_eq!(check(&on("[7002] = true"), "{}"), Vec::<String>::new());
	}

	fn frames(arrow_quest: u32) -> String {
		let one =
			|t: f64| format!("fr({t}, {{ freeMode = true, freeOut = {{}}, freePin = 7003, freePinOpen = true, arrow = {{ key = \"1:1\", x = 50, y = 50, quest = {arrow_quest}, open = true }} }})");
		format!("{{ {} }}", [0.0, 0.5, 1.0, 1.5].map(one).join(", "))
	}

	#[test]
	fn an_arrow_off_the_pinned_quest_for_a_second_and_a_half_breaks_free_pin_first() {
		let out = check(&frames(7001), "{}");
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("free-pin-first"), "{out:?}");
		assert_eq!(check(&frames(7003), "{}"), Vec::<String>::new());
	}

	#[test]
	fn an_arrow_on_a_quest_not_in_the_log_for_a_second_breaks_free_arrow_in_log() {
		let one = |t: f64, open: bool| format!("fr({t}, {{ freeMode = true, freeOut = {{}}, arrow = {{ key = \"1:1\", x = 50, y = 50, quest = 7001, open = {open} }} }})");
		let out = check(&format!("{{ {}, {}, {} }}", one(0.0, false), one(0.5, false), one(1.0, false)), "{}");
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("free-arrow-in-log"), "{out:?}");
		// One frame of lag after a hand-in is no fault.
		assert_eq!(check(&format!("{{ {}, {} }}", one(0.0, true), one(0.5, false)), "{}"), Vec::<String>::new());
	}
}
