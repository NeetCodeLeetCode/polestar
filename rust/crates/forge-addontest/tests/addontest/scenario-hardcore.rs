//! Scenarios of a Hardcore character (C_GameRules.IsHardcoreActive; forge_addontest::scenario): a death there is the
//! end, so the route leads to no deathskip, sends the player on no trip by itself and counts only the quests a
//! careful player takes. The rules of tests/lua/scenario_rules.lua check every frame of simulated evenings with
//! fights, deaths and flights.

use forge_addontest::scenario::{deathskip_guide, played, played_in, scale, seeds, Hunt, Scene, HARDCORE};
use serde_json::json;

const DEATHSKIPS_ON: &str = r#"HopHopQuest.Set("behavior.deathskips", true); stub.advance(0.6)"#;

// The positive control comes first: a softcore character who chose deathskips is led to the die step. Without it
// the Hardcore tests below could pass because the guide never leads there at all.
#[test]
fn a_softcore_character_who_chose_deathskips_is_led_to_the_die_step() {
	let p = played(&deathskip_guide(), DEATHSKIPS_ON, "events = {}", 60);
	assert_eq!(p.stats["kinds"]["die"], json!(true), "{}", p.stats);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
}

#[test]
fn a_hardcore_character_is_never_led_to_a_deathskip_however_the_evening_goes() {
	let mut hunt = Hunt::default();
	for seed in seeds(8) {
		let (count, secs) = (scale(6), scale(100));
		let options = format!("events = SCN.fuzz({seed}, {{ count = {count}, seconds = {secs}, kinds = {{ \"fight\", \"wander\", \"stand\", \"fly\" }} }}), seed = {seed}");
		let p = played(&deathskip_guide(), &format!("{HARDCORE}\n{DEATHSKIPS_ON}"), &options, secs + 20);
		assert_eq!(p.stats["kinds"]["die"], json!(null), "seed {seed}: {}", p.stats);
		hunt.seed(&format!("seed {seed}"), &p.broke);
	}
	hunt.finish();
}

// Hardcore in the card world: the card stays a card and no trip goes by itself, whatever the player does.
#[test]
fn a_hardcore_evening_with_every_kind_of_event_breaks_no_rule() {
	let setup = format!("E = HopHopQuest.Engine\nE.SetGuide(\"test/fields\"); stub.advance(1)\nHopHopQuest.Set(\"behavior.fastestXp\", true); stub.advance(1)\n{HARDCORE}");
	let mut hunt = Hunt::default();
	for seed in seeds(12) {
		let (count, secs) = (scale(8), scale(200));
		let options = format!("events = SCN.fuzz({seed}, {{ count = {count}, seconds = {secs}, xlo = 10, xhi = 90, ylo = 10, yhi = 90, kinds = {{ \"fight\", \"die\", \"fly\", \"wander\", \"stand\", \"autopilot\" }} }}), seed = {seed}");
		let p = played_in(&Scene::cards(), &setup, &options, secs + 40);
		hunt.seed(&format!("seed {seed}"), &p.broke);
	}
	hunt.finish();
}

// The rules themselves, on frames made by hand.
mod rules {
	use forge_addontest::scenario::check;

	#[test]
	fn a_trip_by_itself_on_hardcore_breaks_hardcore_no_trip_by_itself() {
		let out = check("{ fr(0, {}), fr(0.5, { hardcore = true, autoTripStarted = true }) }", "{}");
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("hardcore-no-trip-by-itself"), "{out:?}");
		assert_eq!(check("{ fr(0, {}), fr(0.5, { autoTripStarted = true }) }", "{}"), Vec::<String>::new());
	}

	#[test]
	fn an_arrow_on_a_die_goal_for_a_hardcore_character_breaks_hardcore_no_deathskip() {
		let die = "arrow = { key = \"2:1\", x = 50, y = 50, kind = \"die\" }";
		let out = check(&format!("{{ fr(0, {{ hardcore = true, {die} }}) }}"), "{}");
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("hardcore-no-deathskip"), "{out:?}");
		assert_eq!(check(&format!("{{ fr(0, {{ {die} }}) }}"), "{}"), Vec::<String>::new());
	}

	#[test]
	fn a_ranking_that_counts_a_quest_a_hardcore_character_may_not_take_breaks_hardcore_no_high_quests() {
		let look = |counted: u32| format!("{{ fr(0, {{}}), fr(0.5, {{ hardcore = true, newLook = {{ counted = {counted}, allowed = 3, top = 1 }} }}) }}");
		let out = check(&look(4), "{}");
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("hardcore-no-high-quests"), "{out:?}");
		assert_eq!(check(&look(3), "{}"), Vec::<String>::new());
	}
}
