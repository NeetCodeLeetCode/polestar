//! Scenarios of Free mode (addon/Polestar_FreeMode; forge_addontest::scenario): the character's own quest log as a
//! guide, in the nearest or the most XP a minute order. A simulated player does the work of the quest the arrow names
//! and turns it in, while the player pins a quest, leaves one out, takes another or walks off, and the rules of
//! tests/lua/scenario_rules.lua check every frame.

use forge_addontest::scenario::{played_in, Scene};
use serde_json::json;

fn setup(pick: &str, quests: &str, extra: &str) -> String {
	format!("Polestar.Set(\"free.pick\", \"{pick}\")\ntake({quests})\nassert(F.Start())\nstub.advance(1)\n{extra}")
}

#[test]
fn the_player_works_the_quests_of_the_log_in_either_order_and_breaks_no_rule() {
	for pick in ["near", "xp"] {
		let p = played_in(&Scene::free(), &setup(pick, "7001, 7002, 7003", ""), "events = {}, byQuest = true", 1500);
		assert!(p.broke.is_empty(), "{pick}:\n{}", p.broke.join("\n"));
		assert!(p.stats["freeMode"].as_u64().unwrap() > 0, "{pick}: Free mode never led the arrow: {}", p.stats);
		assert_eq!(p.stats["closed"].as_array().map(|a| a.len()), Some(3), "{pick}: the three quests were handed in: {}", p.stats);
	}
}

#[test]
fn a_pinned_quest_is_led_to_first_and_a_left_out_one_never() {
	let pinned = played_in(&Scene::free(), &setup("near", "7001, 7002, 7003", "F.Pin(7003, true); stub.advance(1)"), "events = {}, byQuest = true", 1500);
	assert!(pinned.broke.is_empty(), "{}", pinned.broke.join("\n"));
	// The first quest handed in is the pinned one.
	assert_eq!(pinned.stats["closed"].as_array().unwrap().first(), Some(&json!(7003)), "{}", pinned.stats);
	let out = played_in(&Scene::free(), &setup("near", "7001, 7002, 7003", "F.LeaveOut(7001, true); stub.advance(1)"), "events = {}, byQuest = true", 1500);
	assert!(out.broke.is_empty(), "{}", out.broke.join("\n"));
	let mut done: Vec<u64> = out.stats["closed"].as_array().unwrap().iter().map(|q| q.as_u64().unwrap()).collect();
	done.sort();
	assert_eq!(done, vec![7002, 7003], "{}", out.stats);
}

// Random evenings: pins, left out quests, new quests from the board, fights and walks, in both orders.
#[test]
fn random_evenings_in_free_mode_break_no_rule() {
	let kinds = r#"{ "fight", "wander", "stand", "pin", "unpin", "leaveout", "take", "take" }"#;
	for pick in ["near", "xp"] {
		for seed in 1..=10 {
			let options = format!("events = SCN.fuzz({seed}, {{ count = 10, seconds = 400, kinds = {kinds}, xlo = 20, xhi = 80, ylo = 20, yhi = 80 }}), byQuest = true, seed = {seed}");
			let p = played_in(&Scene::free(), &setup(pick, "7001, 7002", ""), &options, 500);
			assert!(p.broke.is_empty(), "{pick}, seed {seed}:\n{}", p.broke.join("\n"));
		}
	}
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
