//! Scenarios of the Route advice card (addon/HopHopQuest/UI/RouteAdviceCard.lua, docs/ROUTE-ADVICE.md; forge_addontest::scenario).
//! A simulated evening in Hale's Reach: quests come and go in the log, the player levels up, changes zone, fights, dies,
//! flies, reloads the UI and answers the card, while the rules of tests/lua/scenario_rules.lua check every frame: the
//! pacing (10 minutes apart, 2 an hour), once for each level, Keep it kept, no finished or fresh quest told to be
//! abandoned, and no quest leaves the log unless the player closes it.

use forge_addontest::scenario::{played_in, scale, seeds, Hunt, Scene, HANDS_OFF, HARDCORE};

// The advice on, in the guide next door (as ui-route-advice-card.rs). `extra` is more Lua.
fn setup(extra: &str) -> String {
	format!("local E = HopHopQuest.Engine\nHopHopQuest.Set(\"behavior.routeAdvice\", true)\nE.SetGuide(\"test/near\"); stub.advance(1)\n{extra}\nstub.advance(0.5)")
}

#[test]
fn a_calm_evening_tells_the_far_quest_once_and_breaks_no_rule() {
	let p = played_in(&Scene::advice(), &setup(""), "events = {}, dt = 1", 120);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
	assert_eq!(p.stats["advised"], 1, "{}", p.stats);
	assert_eq!(p.stats["heads"]["OFF COURSE"], true, "{}", p.stats);
}

// Level ups ten minutes apart bring a card each, until two have come in the hour. A reload in between keeps the
// pacing, and the player closing a card is no answer.
#[test]
fn two_cards_an_hour_ten_minutes_apart_whatever_the_reload() {
	let events = r#"{
		{ at = 40, kind = "call", fn = function() CT.Hide() end },
		{ at = 50, kind = "call", fn = function() RAC.Reload() end },
		{ at = 60, kind = "call", fn = function() stub.world.setLevel(21) end },
		{ at = 100, kind = "call", fn = function() stub.now = stub.now + 700 end },
		{ at = 110, kind = "call", fn = function() stub.world.setLevel(22) end },
		{ at = 150, kind = "call", fn = function() CT.Hide() end },
		{ at = 160, kind = "call", fn = function() stub.now = stub.now + 700 end },
		{ at = 170, kind = "call", fn = function() stub.world.setLevel(23) end },
	}"#;
	let p = played_in(&Scene::advice(), &setup(""), &format!("events = {events}, dt = 1"), 200);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
	// The first card at login, none ten minutes short of it, the second after, none for a third in the hour.
	assert_eq!(p.stats["advised"], 2, "{}", p.stats);
}

// A quest taken a minute ago is left alone, and a reload of the interface does not make it look old: the day a quest
// was taken is saved with the character. Ten minutes on, the same quest draws the card.
#[test]
fn a_reload_does_not_make_a_fresh_quest_look_old() {
	// The far quest 7003 is dropped and taken again at 5 s, then the interface reloads at 10 s: the first look comes at login.
	let events = r#"{
		{ at = 1, kind = "call", fn = function() stub.world.abandon(7003) end },
		{ at = 5, kind = "call", fn = function(S) stub.world.accept(7003, ADVICE_OBJ[7003]); S.taken = { [7003] = GetTime() } end },
		{ at = 10, kind = "call", fn = function() RAC.Reload() end },
		{ at = 60, kind = "call", fn = function() stub.now = stub.now + 700; stub.fire("ZONE_CHANGED_NEW_AREA") end },
	}"#;
	let setup = setup("MISSED = {}");
	let p = played_in(&Scene::advice(), &setup, &format!("events = {events}, dt = 1"), 50);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
	assert_eq!(p.stats["advised"], 0, "a quest taken a minute ago draws no card: {}", p.stats);
	let p = played_in(&Scene::advice(), &setup, &format!("events = {events}, dt = 1"), 100);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
	assert_eq!(p.stats["advised"], 1, "ten minutes on, the quest draws the card: {}", p.stats);
}

#[test]
fn a_missed_pickup_and_a_quest_of_the_list_are_told_with_their_own_heads() {
	// The far quest is within the limit, so the list's quest 701 and then the missed pickup are what is left to tell: one
	// look at each place of the ranking, the second after the first is told.
	let extra = "DETOUR[7003] = 10\nstub.world.accept(701, ADVICE_OBJ[701]); stub.world.progress(701, 1, 0)\nstub.now = stub.now + 700";
	let events = r#"{ { at = 40, kind = "call", fn = function() CT.Hide() end }, { at = 60, kind = "call", fn = function() stub.now = stub.now + 700; stub.fire("ZONE_CHANGED_NEW_AREA") end } }"#;
	let p = played_in(&Scene::advice(), &setup(extra), &format!("events = {events}, dt = 1"), 100);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
	assert_eq!(p.stats["advised"], 2, "{}", p.stats);
	assert_eq!(p.stats["heads"]["SLOW QUEST"], true, "{}", p.stats);
	assert_eq!(p.stats["heads"]["MISSED PICKUP"], true, "{}", p.stats);
}

// Autopilot's hands off never asks about a quest the player carries; a Hardcore character keeps the card.
#[test]
fn with_autopilot_on_no_card_asks_and_a_hardcore_character_keeps_it() {
	let on = r#"HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)"#;
	let p = played_in(&Scene::advice(), &setup(on), "events = {}, dt = 1", 120);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
	assert_eq!(p.stats["advised"], 0, "Autopilot's hands off: {}", p.stats);
	let hardcore = format!("{HARDCORE}\n{HANDS_OFF}\nHopHopQuest.Set(\"behavior.nextStop\", false)\nHopHopQuest.Set(\"behavior.routeAdvice\", true)");
	let p = played_in(&Scene::advice(), &setup(&hardcore), "events = {}, dt = 1", 120);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
	assert!(p.stats["advised"].as_u64().unwrap() > 0, "Hardcore keeps the card: {}", p.stats);
}

// Random evenings: the same seed gives the same level ups, zones, reloads, quests, answers, fights, deaths and flights.
#[test]
fn random_evenings_with_route_advice_break_no_rule() {
	let kinds = r#"{ "levelup", "zone", "later", "later", "reload", "take", "take", "detour", "progress", "finish", "answer", "answer", "answer", "fight", "die", "fly", "stand" }"#;
	let mut told = 0;
	let mut hunt = Hunt::default();
	for seed in seeds(10) {
		let (count, secs) = (scale(40), scale(2300));
		let options = format!("events = SCN.fuzz({seed}, {{ count = {count}, seconds = {secs}, kinds = {kinds}, xlo = 5, xhi = 30, ylo = 70, yhi = 95 }}), dt = 2, seed = {seed}");
		let p = played_in(&Scene::advice(), &setup(""), &options, secs + 100);
		hunt.seed(&format!("seed {seed}"), &p.broke);
		told += p.stats["advised"].as_u64().unwrap();
	}
	hunt.finish();
	assert!(told >= seeds(10).count() as u64, "the evenings barely showed a card ({told}): they prove little");
}

// The rules themselves, on frames made by hand.
mod rules {
	use forge_addontest::scenario::check;

	// A frame of the evening: `quest` named by a card (act "Abandon" unless given), or none, at the game's `clock`.
	fn at(t: u32, clock: u32, quest: Option<u32>, extra: &str) -> String {
		let advice = quest.map_or(String::new(), |q| format!("advice = {{ quest = {q}, act = \"Abandon\", progress = 0, ready = false{extra} }}, "));
		format!("fr({t}, {{ clock = {clock}, level = 20, log = {{ [7003] = true }}, {advice} }})")
	}

	fn run(frames: &[String], state: &str) -> Vec<String> {
		check(&format!("{{ {} }}", frames.join(", ")), state)
	}

	fn only(out: &[String], rule: &str) {
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with(rule), "{out:?}");
	}

	#[test]
	fn a_card_less_than_ten_minutes_after_the_last_breaks_route_advice_pace() {
		let soon = [at(0, 0, Some(1), ""), at(1, 100, None, ""), at(2, 599, Some(2), "")];
		only(&run(&soon, "{}"), "route-advice-pace");
		let later = [at(0, 0, Some(1), ""), at(1, 100, None, ""), at(2, 600, Some(2), "")];
		assert_eq!(run(&later, "{}"), Vec::<String>::new());
	}

	#[test]
	fn a_third_card_in_an_hour_breaks_route_advice_pace() {
		let three = [at(0, 0, Some(1), ""), at(1, 100, None, ""), at(2, 700, Some(2), ""), at(3, 800, None, ""), at(4, 1400, Some(3), "")];
		only(&run(&three, "{}"), "route-advice-pace");
		// An hour after the first, the first no longer counts.
		let spread = [at(0, 0, Some(1), ""), at(1, 100, None, ""), at(2, 700, Some(2), ""), at(3, 800, None, ""), at(4, 3600, Some(3), "")];
		assert_eq!(run(&spread, "{}"), Vec::<String>::new());
	}

	#[test]
	fn the_same_quest_twice_at_one_level_breaks_route_advice_once_per_level() {
		let twice = [at(0, 0, Some(1), ""), at(1, 100, None, ""), at(2, 700, Some(1), "")];
		only(&run(&twice, "{}"), "route-advice-once-per-level");
		// A card that stays up is one card, and a new level is a new telling.
		let stays = [at(0, 0, Some(1), ""), at(1, 1, Some(1), "")];
		assert_eq!(run(&stays, "{}"), Vec::<String>::new());
		let next = [at(0, 0, Some(1), ""), at(1, 100, None, ""), "fr(2, { clock = 700, level = 21, advice = { quest = 1, act = \"Abandon\", progress = 0, ready = false } })".to_string()];
		assert_eq!(run(&next, "{}"), Vec::<String>::new());
	}

	#[test]
	fn a_quest_the_player_kept_named_again_breaks_route_advice_keep_is_kept() {
		let frames = [at(0, 0, Some(7003), "")];
		only(&run(&frames, "{ kept = { [7003] = true } }"), "route-advice-keep-is-kept");
		assert_eq!(run(&frames, "{ kept = { [7001] = true } }"), Vec::<String>::new());
	}

	#[test]
	fn a_finished_fresh_or_mostly_done_quest_told_to_be_abandoned_breaks_route_advice_spares() {
		only(&run(&[at(0, 0, Some(7003), ", ready = true")], "{}"), "route-advice-spares-finished-fresh-and-mostly-done");
		only(&run(&[at(0, 0, Some(7003), ", progress = 0.6")], "{}"), "route-advice-spares-finished-fresh-and-mostly-done");
		// Half done is not more than half; and taking is no abandoning.
		assert_eq!(run(&[at(0, 0, Some(7003), ", progress = 0.5")], "{}"), Vec::<String>::new());
		let taken = |clock: u32| run(&[at(0, clock, Some(7003), "")], "{ taken = { [7003] = 100 } }");
		only(&taken(699), "route-advice-spares-finished-fresh-and-mostly-done");
		assert_eq!(taken(700), Vec::<String>::new());
		assert_eq!(run(&["fr(0, { clock = 0, level = 20, advice = { quest = 800, act = \"Take it\", progress = 0, ready = true } })".to_string()], "{}"), Vec::<String>::new());
	}

	#[test]
	fn a_quest_that_leaves_the_log_under_a_card_breaks_route_advice_acts_only_when_told() {
		let gone = [at(0, 0, Some(7003), ""), "fr(1, { clock = 1, level = 20, log = {} })".to_string()];
		only(&run(&gone, "{}"), "route-advice-acts-only-when-told");
		assert_eq!(run(&gone, "{ closed = { [7003] = 0.5 } }"), Vec::<String>::new());
		// With no card up, the log is nobody's business here.
		let quiet = [at(0, 0, None, ""), "fr(1, { clock = 1, level = 20, log = {} })".to_string()];
		assert_eq!(run(&quiet, "{}"), Vec::<String>::new());
	}
}
