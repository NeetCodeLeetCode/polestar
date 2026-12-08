//! Scenarios of the cards and the trip by itself (forge_addontest::scenario, the rules of tests/lua/scenario_rules.lua):
//! the Next stop card (UI/NextStopCard.lua) and its trip by itself with Autopilot's hands off, the On the way toast,
//! and the bar a new place must clear. A simulated evening of fights, deaths, flights and walks plays in the world of
//! ui-next-stop-card.rs while the rules check every frame.

use forge_addontest::scenario::{played_in, scale, seeds, Hunt, Scene, HARDCORE};
use serde_json::json;

// Autopilot's whole mode on, then one of the three ways the card world can look to the player:
//   card     the card asks (Hands.On false, as the card's own tests see it)
//   by_self  hands off: the trip goes by itself with a notice and Back
//   hardcore hands off on a Hardcore character: the card stays, the trip never goes by itself
const AUTOPILOT: &str = r#"HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)"#;
const CARD: &str = r#"HopHopQuest.Hands.On = function() return false end"#;

fn setup(guide: &str, extra: &str) -> String {
	format!("local E = HopHopQuest.Engine\nE.SetGuide(\"{guide}\"); stub.advance(1)\n{AUTOPILOT}\n{extra}\nstub.advance(0.5)")
}

#[test]
fn a_calm_evening_in_the_card_world_breaks_no_rule_and_the_card_shows() {
	let p = played_in(&Scene::cards(), &setup("test/far", CARD), "events = {}", 120);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
	assert!(p.stats["cards"].as_u64().unwrap() > 0, "the card never showed: {}", p.stats);
}

#[test]
fn a_calm_evening_with_hands_off_sends_the_trip_by_itself_and_asks_nothing() {
	let p = played_in(&Scene::cards(), &setup("test/fields", ""), "events = {}", 120);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
	assert!(p.stats["trips"].as_u64().unwrap() > 0, "no trip went by itself: {}", p.stats);
	assert_eq!(p.stats["asks"], json!(0), "{}", p.stats);
}

#[test]
fn a_hardcore_character_keeps_the_card_and_gets_no_trip_by_itself() {
	let p = played_in(&Scene::cards(), &setup("test/fields", HARDCORE), "events = {}", 120);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
	assert_eq!(p.stats["trips"], json!(0), "a trip went by itself on Hardcore: {}", p.stats);
	assert!(p.stats["cards"].as_u64().unwrap() > 0, "Hardcore keeps the card: {}", p.stats);
}

// Random evenings: the same seed gives the same fights, deaths, flights and walks, in each way the world can look.
#[test]
fn random_evenings_in_the_card_world_break_no_rule() {
	let kinds = r#"{ "fight", "fight", "die", "fly", "wander", "stand" }"#;
	let mut hunt = Hunt::default();
	for (mode, guide, extra) in [("card", "test/far", CARD), ("hands off", "test/fields", ""), ("Hardcore", "test/fields", HARDCORE)] {
		for seed in seeds(12) {
			let (count, secs) = (scale(8), scale(200));
			let options = format!("events = SCN.fuzz({seed}, {{ count = {count}, seconds = {secs}, kinds = {kinds}, xlo = 10, xhi = 90, ylo = 10, yhi = 90 }}), seed = {seed}");
			let p = played_in(&Scene::cards(), &setup(guide, extra), &options, secs + 40);
			hunt.seed(&format!("{mode}, seed {seed}"), &p.broke);
		}
	}
	hunt.finish();
}

// Marshal Hale's quest 7110 is open again in Hale's Reach, and the open guide plays in Merrow Fields: the near hub is
// no better than 1.5 times the guide's own zone, so no card argues against the guide. A bar below 1.5 shows the card.
const HALE_OPEN: &str = "w.completed[7110] = nil";

#[test]
fn a_zone_that_pays_less_than_one_and_a_half_times_the_open_guides_zone_is_never_named() {
	for (mode, extra) in [("card", CARD), ("hands off", "")] {
		let p = played_in(&Scene::cards(), &setup("test/fields", &format!("{HALE_OPEN}\n{extra}")), "events = {}", 200);
		assert!(p.broke.is_empty(), "{mode}:\n{}", p.broke.join("\n"));
	}
}

// The rules of the cards, on frames made by hand: each breaks on the fault it names and on nothing near it.
mod rules {
	use forge_addontest::scenario::check;

	fn card(frame: &str) -> Vec<String> {
		check(&format!("{{ fr(0, {{}}), fr(0.5, {{ {frame} }}) }}"), "{}")
	}

	#[test]
	fn a_card_that_comes_up_in_combat_dead_or_on_a_flight_breaks_no_card_while_busy() {
		for busy in ["combat = true", "dead = true", "taxi = true", "blocked = \"instance\""] {
			let out = card(&format!("card = \"nextstop\", {busy}"));
			assert_eq!(out.len(), 1, "{busy}: {out:?}");
			assert!(out[0].starts_with("no-card-while-busy"), "{out:?}");
		}
		assert_eq!(card("card = \"nextstop\""), Vec::<String>::new());
		// A card already up when the fight begins stays: only a card that comes up counts.
		let out = check("{ fr(0, { card = \"nextstop\" }), fr(0.5, { card = \"nextstop\", combat = true }) }", "{}");
		assert_eq!(out, Vec::<String>::new());
	}

	// Every card counts, the class quest heads-up too (a card with no kind of its own samples as "classquest").
	#[test]
	fn a_class_card_that_comes_up_in_combat_breaks_no_card_while_busy() {
		let out = card("card = \"classquest\", combat = true");
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("no-card-while-busy"), "{out:?}");
		assert_eq!(card("card = \"classquest\""), Vec::<String>::new());
	}

	// A fight holds every planner: the arrow's takes, the step reorder and a trip by itself (finding 9 of the routing review).
	#[test]
	fn a_planner_that_moves_in_a_fight_breaks_no_planner_move_in_combat() {
		let out = check("{ fr(0, { combat = true }), fr(0.5, { combat = true, moved = \"aim aim\" }) }", "{}");
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("no-planner-move-in-combat"), "{out:?}");
		// Out of a fight, or on the frame the fight begins, a move is fine.
		assert_eq!(check("{ fr(0, {}), fr(0.5, { moved = \"aim aim\" }) }", "{}"), Vec::<String>::new());
		assert_eq!(check("{ fr(0, {}), fr(0.5, { combat = true, moved = \"aim aim\" }) }", "{}"), Vec::<String>::new());
	}

	#[test]
	fn a_card_that_takes_the_place_of_another_breaks_no_card_over_card() {
		let out = check("{ fr(0, { card = \"nextstopauto\" }), fr(0.5, { card = \"classquest\" }) }", "{}");
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("no-card-over-card"), "{out:?}");
		// A card that comes up after the other went, or the same card again, is fine.
		assert_eq!(check("{ fr(0, { card = \"nextstopauto\" }), fr(0.5, {}), fr(1, { card = \"classquest\" }) }", "{}"), Vec::<String>::new());
		assert_eq!(check("{ fr(0, { card = \"nextstop\" }), fr(0.5, { card = \"nextstop\" }) }", "{}"), Vec::<String>::new());
		// The other card went between the two frames (a hide counted), then this one came up: no replacement.
		assert_eq!(check("{ fr(0, { card = \"routeadvice\", cardHides = 1 }), fr(0.5, { card = \"levelUp\", cardHides = 2 }) }", "{}"), Vec::<String>::new());
	}

	#[test]
	fn a_trip_by_itself_while_blocked_breaks_no_card_while_busy() {
		let out = card("autoTripStarted = true, taxi = true");
		assert_eq!(out.len(), 1, "{out:?}");
	}

	#[test]
	fn a_card_or_toast_with_autopilot_on_breaks_autopilot_asks_nothing_except_for_hardcore() {
		assert_eq!(card("autopilot = true, card = \"nextstop\"").len(), 1);
		assert_eq!(card("autopilot = true, toast = true").len(), 1);
		assert_eq!(card("autopilot = true, card = \"nextstop\", hardcore = true"), Vec::<String>::new());
		assert_eq!(card("autopilot = true, card = \"nextstopauto\""), Vec::<String>::new());
		assert_eq!(card("card = \"nextstop\", toast = true"), Vec::<String>::new());
	}

	#[test]
	fn a_bank_notice_in_a_fight_on_a_flight_or_with_autopilot_on_breaks_bank_notice_quiet() {
		for busy in ["combat = true", "dead = true", "taxi = true", "blocked = \"instance\"", "autopilot = true"] {
			let out = check(&format!("{{ fr(0, {{}}), fr(0.5, {{ bankShown = 1, bankKey = \"750\", {busy} }}) }}"), "{}");
			assert_eq!(out.len(), 1, "{busy}: {out:?}");
			assert!(out[0].starts_with("bank-notice-quiet"), "{out:?}");
		}
		assert_eq!(check("{ fr(0, {}), fr(0.5, { bankShown = 1, bankKey = \"750\" }) }", "{}"), Vec::<String>::new());
		// A notice already counted before the fight began is not a new one.
		assert_eq!(check("{ fr(0, { bankShown = 1 }), fr(0.5, { bankShown = 1, combat = true }) }", "{}"), Vec::<String>::new());
	}

	#[test]
	fn a_second_bank_notice_for_an_item_still_in_the_bank_breaks_bank_notice_once() {
		let twice = "{ fr(0, {}), fr(0.5, { bankShown = 1, bankKey = \"750\", bankCleared = 0 }), fr(1, { bankShown = 2, bankKey = \"750\", bankCleared = 0 }) }";
		let out = check(twice, "{}");
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("bank-notice-once"), "{out:?}");
		// The bank held none of it in between (the item was taken out), or it is another item.
		let back = "{ fr(0, {}), fr(0.5, { bankShown = 1, bankKey = \"750\", bankCleared = 0 }), fr(1, { bankShown = 2, bankKey = \"750\", bankCleared = 1 }) }";
		assert_eq!(check(back, "{}"), Vec::<String>::new());
		let other = "{ fr(0, {}), fr(0.5, { bankShown = 1, bankKey = \"750\", bankCleared = 0 }), fr(1, { bankShown = 2, bankKey = \"751\", bankCleared = 0 }) }";
		assert_eq!(check(other, "{}"), Vec::<String>::new());
	}

	#[test]
	fn a_place_that_pays_less_than_one_and_a_half_times_staying_breaks_reroute_clears_the_bar() {
		let look = |top: f64| format!("newLook = {{ top = {top}, stay = 1.0, reason = \"leave\" }}");
		let out = card(&look(1.4));
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("reroute-clears-the-bar"), "{out:?}");
		assert_eq!(card(&look(1.5)), Vec::<String>::new());
	}

	#[test]
	fn a_zone_that_pays_less_than_one_and_a_half_times_the_guides_own_zone_breaks_reroute_clears_the_bar() {
		let look = |top: f64| format!("newLook = {{ top = {top}, own = 1.0, topMap = 9001, guideZone = 9002, reason = \"best\" }}");
		assert_eq!(card(&look(1.3)).len(), 1);
		assert_eq!(card(&look(1.6)), Vec::<String>::new());
		// The guide's own zone is no other zone.
		assert_eq!(card("newLook = { top = 1.0, own = 1.0, topMap = 9002, guideZone = 9002, reason = \"guide\" }"), Vec::<String>::new());
	}

	#[test]
	fn a_trip_by_itself_or_a_card_after_back_at_the_same_level_and_map_breaks_back_holds() {
		let back = "{ back = { t = 0, level = 20, map = 9001 } }";
		let frames = |frame: &str| format!("{{ fr(0, {{ level = 20, map = 9001 }}), fr(600, {{ level = 20, map = 9001, {frame} }}) }}");
		for what in ["autoTripStarted = true", "card = \"nextstopauto\"", "card = \"nextstop\""] {
			let out = check(&frames(what), back);
			assert_eq!(out.len(), 1, "{what}: {out:?}");
			assert!(out[0].starts_with("back-holds"), "{out:?}");
		}
		// A new level or map ends the hold; with no Back there is nothing to hold.
		assert_eq!(check("{ fr(0, { level = 20, map = 9001 }), fr(600, { level = 21, map = 9001, autoTripStarted = true }) }", back), Vec::<String>::new());
		assert_eq!(check("{ fr(0, { level = 20, map = 9001 }), fr(600, { level = 20, map = 9002, autoTripStarted = true }) }", back), Vec::<String>::new());
		assert_eq!(check(&frames("autoTripStarted = true"), "{}"), Vec::<String>::new());
	}

	#[test]
	fn a_place_in_the_world_under_one_and_a_half_times_the_guide_for_the_level_breaks_level_guide_first() {
		let look = |kind: &str, top: f64| format!("{{ fr(0, {{ newLook = {{ counted = 2, allowed = 2, top = {top}, level = 2, topKind = \"{kind}\" }} }}) }}");
		let out = check(&look("zone", 2.5), "{}");
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("level-guide-first"), "{out:?}");
		assert_eq!(check(&look("zone", 3.0), "{}"), Vec::<String>::new());
		assert_eq!(check(&look("guide", 2.0), "{}"), Vec::<String>::new());
	}

	#[test]
	fn a_place_that_counts_a_holiday_unseen_or_left_quest_breaks_no_closed_giver() {
		let look = |closed: &str| format!("{{ fr(0, {{ newLook = {{ counted = 2, allowed = 2, top = 3, closed = {closed} }} }}) }}");
		let out = check(&look(r#"{ "7101 (unseen)" }"#), "{}");
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("no-closed-giver") && out[0].contains("7101 (unseen)"), "{out:?}");
		assert_eq!(check(&look("{}"), "{}"), Vec::<String>::new());
	}

	// The user's report of 2026-12-04: Hearts of Zeal (1113) offered at Undercity while Going, Going, Guano! (1109) was in
	// the log and not handed in. The frame lists each "take" row the one offer rule (Lookup.OfferBlock) shuts.
	#[test]
	fn a_row_that_offers_a_quest_with_a_prerequisite_in_the_log_breaks_no_offer_before_prerequisite() {
		let offers = |list: &str| format!("{{ fr(0, {{ offers = {list} }}) }}");
		let out = check(&offers(r#"{ "1113 (pre)" }"#), "{}");
		assert_eq!(out.len(), 1, "{out:?}");
		assert!(out[0].starts_with("no-offer-before-prerequisite") && out[0].contains("1113 (pre)"), "{out:?}");
		assert_eq!(check(&offers("{}"), "{}"), Vec::<String>::new());
	}
}

// The player presses Back to the guide on the banner while a trip by itself is on. Then the place it led to is done
// (its quests taken), so the next best place, Marshal Hale's hub, tops the ranking, and the evening goes on past Next
// stop's ten-minute gap. No trip by itself and no card comes back at the same level and map (rule back-holds). The
// user's report of 2026-12-02: a Back on the banner, then a trip to the next place 20 s on.
#[test]
fn a_back_on_the_banner_holds_through_the_evening() {
	let events = r#"events = {
		{ at = 1, kind = "back", when = "on-trip" },
		{ at = 2, kind = "call", fn = function()
			w.accept(7110, {}, "Quest 7110")
			stub.fire("QUEST_LOG_UPDATE")
		end },
	}"#;
	let p = played_in(&Scene::cards(), &setup("test/far", HALE_OPEN), events, 700);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
	assert_eq!(p.stats["trips"], json!(1), "only the first trip, before the Back: {}", p.stats);
}

// Scout Merrow's hub's three quests are not seen on Forever yet (the Codex's `unseen`, as the Nightmare Incursion
// missions). A card or a trip by itself never counts them for a place (rule no-closed-giver), in either way the card
// world can look. The user's report of 2026-12-02: a trip to a giver who was not there.
const MERROW_UNSEEN: &str = r#"
local CQ = HopHopQuest.Codex.Quest
HopHopQuest.Codex.Quest = function(id)
	local r = CQ(id)
	if r and (r.id == 7101 or r.id == 7102 or r.id == 7103) then r.unseen = true end
	return r
end
"#;

#[test]
fn a_giver_not_seen_on_forever_is_never_counted_for_a_place() {
	for (mode, extra) in [("card", format!("{CARD}\n{MERROW_UNSEEN}")), ("hands off", MERROW_UNSEEN.to_string())] {
		let p = played_in(&Scene::cards(), &setup("test/far", &extra), "events = {}", 120);
		assert!(p.broke.is_empty(), "{mode}: {}", p.broke.join("\n"));
	}
}

// Scout Merrow's hub's three quests are a dungeon's own (the dungeon mark): a run inside finishes them, so a hub or zone never
// counts them as field work (rule no-dungeon-quest-as-field-work), in either way the card world can look. The friend's report of
// 2026-12-05: Next stop sent a level 13 Hunter to Varimathras for The Power to Destroy..., a Ragefire Chasm quest.
const MERROW_DUNGEON: &str = r#"
local D = HopHopQuest.Dungeons
D.QuestMark = function(id) if id == 7101 or id == 7102 or id == 7103 then return { key = "tdun" } end end
"#;

#[test]
fn a_dungeons_own_quest_is_never_counted_as_field_work_for_a_place() {
	for (mode, extra) in [("card", format!("{CARD}\n{MERROW_DUNGEON}")), ("hands off", MERROW_DUNGEON.to_string())] {
		let p = played_in(&Scene::cards(), &setup("test/far", &extra), "events = {}", 120);
		assert!(p.broke.is_empty(), "{mode}: {}", p.broke.join("\n"));
	}
}

// The open guide for 15 to 18 at level 20, and the guide for the level in Merrow Fields with Scout Merrow's hub's
// quests; the other leveling guides are out of the suggestions. Past the open guide's top, every look weighs the guide
// for the level before a place in the world (rule level-guide-first), with the card and hands off. The user's report
// of 2026-12-02: a level 29 in a guide for 24 to 27 was sent to a place across the world.
const PAST: &str = r#"
for _, id in ipairs({ "test/far", "test/zone", "test/near", "test/low", "test/merrow", "test/fields" }) do HopHopQuest.Guides.Get(id).category = "Other" end
HopHopQuest.RegisterGuide({ id = "test/past", pack = "test", title = "Hale's Reach", minLevel = 15, maxLevel = 18, steps = {
	{ title = "Far away", goals = { { t = "goto", map = 9003, x = 50, y = 50, text = "Far camp" } } },
} })
HopHopQuest.RegisterGuide({ id = "test/merrowq", pack = "test", title = "Merrow Fields", zone = 9002, minLevel = 19, maxLevel = 23, steps = {
	{ title = "The hub", goals = {
		{ t = "accept", quest = 7101, title = "Merrow's Errand", npc = 5101, npcName = "Scout Merrow", map = 9002, x = 60, y = 40 },
		{ t = "accept", quest = 7102, title = "Oake's Fields", npc = 5102, npcName = "Farmer Oake", map = 9002, x = 61, y = 41 },
		{ t = "accept", quest = 7103, title = "Pell's Watch", npc = 5103, npcName = "Warden Pell", map = 9002, x = 62, y = 40 },
	} },
} })
"#;

#[test]
fn past_the_guides_top_the_guide_for_the_level_comes_first_through_the_evening() {
	let kinds = r#"{ "fight", "die", "fly", "wander", "stand" }"#;
	for (mode, extra) in [("card", CARD), ("hands off", "")] {
		let options = format!("events = SCN.fuzz(3, {{ count = 6, seconds = 160, kinds = {kinds}, xlo = 10, xhi = 90, ylo = 10, yhi = 90 }}), seed = 3");
		let p = played_in(&Scene::cards(), &format!("{PAST}\n{}", setup("test/past", extra)), &options, 200);
		assert!(p.broke.is_empty(), "{mode}: {}", p.broke.join("\n"));
		// Coverage: the guide for the level was weighed (the card on the banner, or a switch by itself to it).
		assert_eq!(p.stats["places"], "1:1", "{mode}: {}", p.stats);
	}
}
