//! The next-stop heads-up (addon/HopHopQuest/UI/NextStopCard.lua, behavior.nextStop) and its places (Core/NextStopPlaces.lua):
//! with Fastest XP on in a level-range guide, and the guide's own arrow far off in another zone (or the guide outgrown), a
//! card names the best place for XP for each minute, told once for each place and level, with Go (a trip) and Turn these
//! off. A guide that fits the level with its arrow in the player's zone leads on: no card, however far its next goal is. The whole addon on the stub
//! world, with the synthetic Codex tests/fixtures/codex/free-mode.json (the same one as free-mode.rs): a Human Warrior at
//! level 20 in Hale's Reach (map 9001), whose quests are done, so Merrow Fields (map 9002) has four to take (three at
//! Scout Merrow's hub, one across the fields).

use forge_addontest::codex::{fixture, write_codex_pack, CodexOpts, CodexPack};
use forge_addontest::{emitted, Addon, RunAddon, TEST_PACK};
use serde_json::{json, Value};

thread_local! {
	static PACK: CodexPack = write_codex_pack(&fixture("free-mode.json"), &CodexOpts::default());
}

fn maps() -> String {
	let codex = fixture("free-mode.json");
	let mut frames: Vec<(&String, &Value)> = codex["frames"].as_object().unwrap().iter().collect();
	frames.sort_by_key(|(id, _)| id.parse::<u64>().unwrap_or(u64::MAX));
	frames
		.into_iter()
		.map(|(id, f)| {
			format!(
				"w.addMap({id}, {{ name = {}, c = {}, left = {}, right = {}, top = {}, bottom = {} }})",
				serde_json::to_string(&codex["zones"][id.as_str()]["name"]).unwrap(),
				f["c"],
				f["left"],
				f["right"],
				f["top"],
				f["bottom"]
			)
		})
		.collect::<Vec<_>>()
		.join("\n")
}

// A level-range guide whose arrow is far off in another zone (Far Isle), one whose arrow is far off (over five minutes)
// in the player's zone, one whose arrow is near, and one that is not a level-range guide.
const GUIDES: &str = r#"
HopHopQuest.RegisterGuide({ id = "test/far", pack = "test", title = "Far", minLevel = 1, maxLevel = 60, steps = {
	{ title = "Far away", goals = { { t = "goto", map = 9003, x = 50, y = 50, text = "Far camp" } } },
} })
HopHopQuest.RegisterGuide({ id = "test/zone", pack = "test", title = "Zone", minLevel = 1, maxLevel = 60, steps = {
	{ title = "Across the zone", goals = { { t = "goto", map = 9001, x = 95, y = 10, text = "Far camp" } } },
} })
HopHopQuest.RegisterGuide({ id = "test/near", pack = "test", title = "Near", minLevel = 1, maxLevel = 60, steps = {
	{ title = "Next door", goals = { { t = "goto", map = 9001, x = 12, y = 88, text = "Near camp" } } },
} })
HopHopQuest.RegisterGuide({ id = "test/dungeon", pack = "test", title = "Dungeon", category = "Dungeons", minLevel = 1, maxLevel = 60, steps = {
	{ title = "Far away", goals = { { t = "goto", map = 9001, x = 95, y = 10, text = "Far camp" } } },
} })
"#;

const PRELUDE: &str = r#"
local E, CT, NSC, FX = HopHopQuest.Engine, HopHopQuest.UI.ClassToast, HopHopQuest.UI.NextStopCard, HopHopQuest.FastestXP
-- The card's own tests see the card: with Autopilot on the trip goes by itself (Core/Hands.lua), which the tests of
-- NSC.Auto ask for with `autoOn()`.
local HANDS_ON = HopHopQuest.Hands.On
HopHopQuest.Hands.On = function() return false end
function autoOn() HopHopQuest.Hands.On = HANDS_ON end
-- The card's own words; the advisor's lines (fork.betterWay) have their own tests.
HopHopQuest.Set("fork.betterWay", false)
function card()
	local m = CT.current
	if not m then return false end
	return { kind = m.kind, title = m.title, lines = m.giver, route = m.route, act = m.act and m.act.label or false,
		off = m.off and m.off.label or false }
end
-- Look until the scan has ended (a slice a frame).
function look()
	NSC.Look()
	stub.advance(1)
	NSC.Look()
	stub.advance(1)
end
"#;

fn run(script: &str) -> Value {
	run_with(&PACK.with(|p| p.stub_lua.clone()), script)
}

fn run_with(pack: &str, script: &str) -> Value {
	let before = format!(
		"{pack}\nlocal w = stub.world\n{}\nw.level, w.race, w.raceName, w.faction = 20, \"Human\", \"Human\", \"Alliance\"\nw.class, w.className = \"WARRIOR\", \"Warrior\"\nw.moveTo(9001, 10, 90)\nw.complete({{ 7001, 7002, 7003, 7004, 7005, 7106, 7110 }})",
		maps()
	);
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before,
		addons: vec![Addon::name("HopHopQuest")],
		login: true,
		// A new account opens Install at login, and cards wait while it is up: close it as the player does.
		script: format!("HopHopQuest.UI.Welcome.Hide()\nHopHopQuest.CharState().welcomeSeen = 1\n{TEST_PACK}\n{GUIDES}\nstub.advance(0.5)\n{PRELUDE}\n{script}"),
		..Default::default()
	})
	.remove(0)
}

#[test]
fn with_fastest_xp_on_and_nothing_near_the_card_names_the_zone_with_the_most_xp_for_the_trip() {
	let out = run(r#"
		E.SetGuide("test/far"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		look()
		emit({ card = card(), leveling = E.IsLeveling() })"#);
	assert_eq!(out["leveling"], true);
	assert_eq!(out["card"]["kind"], "nextstop");
	assert_eq!(out["card"]["title"], "Go to Merrow Fields");
	let lines = out["card"]["lines"].as_str().unwrap();
	assert!(lines.starts_with("3 quests for your level at Merrow Fields. About "), "{lines}");
	assert_eq!(out["card"]["act"], "Go");
	assert_eq!(out["card"]["off"], "Turn these off");
}

#[test]
fn it_is_told_once_for_a_place_and_level_and_not_at_all_when_the_setting_or_the_guide_says_no() {
	let out = run(r#"
		local r = {}
		E.SetGuide("test/far"); stub.advance(1)
		look()
		r.modeOff = card() and card().kind
		CT.Hide()
		look()
		r.modeOffAgain = card()
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		look()
		r.first = card() and card().kind
		CT.Hide()
		look()
		r.again = card()
		HopHopQuest.Set("behavior.nextStop", false); stub.advance(1)
		w.level = 20
		HopHopQuest.Set("behavior.nextStop", true)
		E.SetGuide("test/dungeon"); stub.advance(1)
		look()
		r.dungeonGuide = card()
		emit(r)"#);
	// With Autopilot off the card asks once with its reason (the routing review of 2026-12-02, finding 8): the same place at
	// the same level is told once, and Autopilot on does not ask again.
	assert_eq!(out["modeOff"], "nextstop");
	assert_eq!(out["modeOffAgain"], false);
	assert_eq!(out["first"], json!(false));
	assert_eq!(out["again"], false);
	assert_eq!(out["dungeonGuide"], false);
}

// The ranking moves as the player walks, so a second place can come up soon after the first card. It waits NSC.GAP
// seconds, unless the level or the zone changed.
#[test]
fn a_card_for_another_place_waits_ten_minutes() {
	let out = run(r#"
		local r = {}
		E.SetGuide("test/far"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		look()
		r.first = card() and card().kind
		CT.Hide()
		HopHopQuest.CharState().nextStop.shown = {}
		look()
		r.soon = card()
		stub.advance(HopHopQuest.UI.NextStopCard.GAP + 1)
		look()
		r.later = card() and card().kind
		emit(r)"#);
	assert_eq!(out, json!({ "first": "nextstop", "soon": false, "later": "nextstop" }));
}

#[test]
fn no_card_while_the_guides_own_arrow_is_near() {
	let out = run(r#"
		E.SetGuide("test/near"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		look()
		emit({ card = card() })"#);
	assert_eq!(out["card"], false);
}

#[test]
fn no_card_while_the_guide_fits_the_level_and_its_arrow_is_in_this_zone_however_far() {
	// The arrow is 2,400 yd off in Hale's Reach, over five minutes: the guide leads on. The outgrown guide with its arrow
	// at the same point gets the card.
	let out = run(&format!(
		r#"
		{OUTGROWN}
		local r = {{}}
		E.SetGuide("test/zone"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		look()
		r.zone = card()
		E.SetGuide("test/low"); stub.advance(1)
		look()
		r.low = card() and card().title
		emit(r)"#
	));
	assert_eq!(out["zone"], false);
	assert_eq!(out["low"], "Go to Merrow Fields");
}

#[test]
fn off_hides_the_card_and_sets_the_setting_off() {
	let out = run(r#"
		E.SetGuide("test/far"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		look()
		CT.current.off.run()
		emit({ on = HopHopQuest.Get("behavior.nextStop") })"#);
	assert_eq!(out, json!({ "on": false }));
}

// A guide in range whose zone is Merrow Fields, so Go takes the trip and the answer holds for its levels (18 to 25).
#[test]
fn a_go_holds_for_the_levels_of_the_zone_guide_and_is_kept_for_the_character() {
	let out = run(&format!(
		r#"
		{OUTGROWN}
		{FIELDS}
		local r = {{}}
		E.SetGuide("test/fields"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		look()
		r.first = card() and card().title
		r.ok = CT.current.act.run()
		CT.Hide()
		local saved = HopHopQuestCharDB.nextStop
		r.shown = saved.shown["zone:9002"]
		r.answered = saved.answered["zone:9002"]
		-- The next level, still inside the zone guide's levels: no card, and the log says why.
		w.level = 22; stub.fire("PLAYER_LEVEL_UP"); stub.advance(3)
		look()
		r.nextLevel = card()
		r.why = HopHopQuest.NextStopLog.Last().why
		local place = {{ id = "zone:9002", kind = "zone", map = 9002 }}
		r.inside = NSC.Heard(place, 25) == "answered"
		r.outside = NSC.Heard(place, 26) == nil
		emit(r)"#
	));
	assert_eq!(out["first"], "Go to Merrow Fields");
	assert_eq!(out["ok"], true);
	assert_eq!(out["shown"], 20);
	assert_eq!(out["answered"], json!({ "lo": 18, "hi": 25, "how": "go" }));
	assert_eq!(out["nextLevel"], false, "{out}");
	assert_eq!(out["why"], "no card: you answered (go) for this place, good for levels 18 to 25");
	assert_eq!(out["inside"], true);
	assert_eq!(out["outside"], true);
}

#[test]
fn later_and_the_close_button_hold_for_the_zone_guides_levels_too() {
	let out = run(&format!(
		r#"
		{OUTGROWN}
		{FIELDS}
		local r = {{}}
		E.SetGuide("test/fields"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		look()
		r.first = card() and card().title
		CT.Later()
		r.answered = HopHopQuestCharDB.nextStop.answered["zone:9002"]
		w.level = 23; stub.fire("PLAYER_LEVEL_UP"); stub.advance(3)
		look()
		r.nextLevel = card()
		r.why = HopHopQuest.NextStopLog.Last().why
		emit(r)"#
	));
	assert_eq!(out["first"], "Go to Merrow Fields");
	assert_eq!(out["answered"], json!({ "lo": 18, "hi": 25, "how": "later" }));
	assert_eq!(out["why"], "no card: you answered (later) for this place, good for levels 18 to 25");
	assert_eq!(out["nextLevel"], false, "{out}");
}

#[test]
fn a_card_that_ran_out_without_an_answer_is_told_again_only_at_the_next_level() {
	let out = run(&format!(
		r#"
		{OUTGROWN}
		{FIELDS}
		local r = {{}}
		E.SetGuide("test/fields"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		look()
		CT.Hide()
		r.answered = HopHopQuestCharDB.nextStop.answered["zone:9002"]
		look()
		r.sameLevel = card()
		r.why = HopHopQuest.NextStopLog.Last().why
		emit(r)"#
	));
	assert_eq!(out["answered"], Value::Null);
	assert_eq!(out["sameLevel"], false);
	assert_eq!(out["why"], "no card: this place was shown at this level");
}

#[test]
fn go_takes_a_trip_to_the_hub_of_the_place() {
	let out = run(r#"
		E.SetGuide("test/far"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		look()
		local ok = CT.current.act.run()
		local t = HopHopQuest.Nav.GetTarget and HopHopQuest.Nav.GetTarget()
		emit({ ok = ok, map = t and t.map, hidden = CT.current == nil or not CT.current })"#);
	assert_eq!(out["ok"], true);
	assert_eq!(out["map"], 9002);
}

// An outgrown guide (5-15 at level 20) and the leveling guide of Merrow Fields (map 9002) for the level, with the
// test pack as the suggestions' source.
const OUTGROWN: &str = r#"
HopHopQuest.Set("behavior.suggestFrom", "test")
HopHopQuest.RegisterGuide({ id = "test/low", pack = "test", title = "Low", minLevel = 5, maxLevel = 15, steps = {
	{ title = "Far away", goals = { { t = "goto", map = 9001, x = 95, y = 10, text = "Far camp" } } },
} })
HopHopQuest.RegisterGuide({ id = "test/merrow", pack = "test", title = "Merrow", zone = 9002, minLevel = 18, maxLevel = 25, steps = {
	{ title = "Fields", goals = { { t = "goto", map = 9002, x = 50, y = 50, text = "Fields" } } },
} })
"#;

// A guide in range whose zone is Merrow Fields, with its arrow far off there.
const FIELDS: &str = r#"
HopHopQuest.RegisterGuide({ id = "test/fields", pack = "test", title = "Fields", zone = 9002, minLevel = 18, maxLevel = 25, steps = {
	{ title = "Far end", goals = { { t = "goto", map = 9002, x = 90, y = 90, text = "Far end" } } },
} })
"#;

#[test]
fn go_switches_the_guide_and_the_route_for_a_place_in_another_zone_or_an_outgrown_guide_and_the_card_says_so() {
	let play = |open: &str| {
		run(&format!(
			r#"
		{OUTGROWN}
		{FIELDS}
		E.SetGuide("{open}"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		look()
		local c = card()
		local ok = CT.current and CT.current.act.run()
		stub.advance(1)
		local wp, trip = E.GetWaypoint(), HopHopQuest.Nav.Trip()
		emit({{ title = c and c.title, route = c and c.route, ok = ok, guide = E.GetGuide().id, map = wp and wp.map,
			trip = trip and trip.name or false }})"#
		))
	};
	// Outgrown: the card says so and names the guide Go opens; its own arrow leads there, with no trip.
	let low = play("test/low");
	assert_eq!(low["title"], "Go to Merrow Fields");
	assert_eq!(low["route"], "You have outleveled Low. Go opens Merrow, the guide for your level there.");
	assert_eq!(low["ok"], true);
	assert_eq!(low["guide"], "test/merrow", "the guide for the level of the place's zone opens: {low}");
	assert_eq!(low["map"], 9002, "and its arrow leads there");
	assert_eq!(low["trip"], false);
	// In range, with its next goal in another zone than the place's: the same switch, after the reason.
	let far = play("test/far");
	assert_eq!(far["route"], "Nothing near you pays more for the time. Go opens Merrow, the guide for your level there.");
	assert_eq!(far["guide"], "test/merrow", "{far}");
	// In range, and the guide of the place's zone: it stays, and Go takes the trip.
	let fields = play("test/fields");
	assert_eq!(fields["route"], "Nothing near you pays more for the time.");
	assert_eq!(fields["guide"], "test/fields", "{fields}");
	assert_eq!(fields["trip"], "Scout Merrow");
}

// With Autopilot off the card asks once with its reason, and Go switches the guide and the route together (the routing
// review of 2026-12-02, finding 8). Before, the card never showed with Autopilot off.
#[test]
fn with_autopilot_off_the_card_asks_once_and_go_switches_the_guide_and_the_route_together() {
	let out = run(&format!(
		r#"
		{OUTGROWN}
		{FIELDS}
		E.SetGuide("test/far"); stub.advance(1)
		local auto = HopHopQuest.FastestXP.On()
		look()
		local c = card()
		local ok = CT.current and CT.current.act.run()
		stub.advance(1)
		local wp, trip = E.GetWaypoint(), HopHopQuest.Nav.Trip()
		emit({{ auto = auto, kind = c and c.kind or false, route = c and c.route, ok = ok, guide = E.GetGuide().id, map = wp and wp.map }})"#
	));
	assert_eq!(out["auto"], false);
	assert_eq!(out["kind"], "nextstop", "a card, not the notice of a trip that went by itself: {out}");
	assert_eq!(out["route"], "Nothing near you pays more for the time. Go opens Merrow, the guide for your level there.", "{out}");
	assert_eq!(out["guide"], "test/merrow", "Go switched the guide: {out}");
	assert_eq!(out["map"], 9002, "and its arrow leads there: {out}");
}

// A guide in range whose zone is Merrow Fields, with its arrow near the player's side of the zone: nearer than Scout
// Merrow's hub, the richest, and still over the five minutes that keep the card away.
const FIELDS_NEAR: &str = r#"
HopHopQuest.RegisterGuide({ id = "test/fieldsnear", pack = "test", title = "Fields near", zone = 9002, minLevel = 18, maxLevel = 25, steps = {
	{ title = "Near end", goals = { { t = "goto", map = 9002, x = 25, y = 70, text = "Near end" } } },
} })
"#;

#[test]
fn the_guides_own_arrow_in_the_zone_is_its_way_in_when_it_is_nearer_than_the_richest_hub() {
	let out = run(&format!(
		r#"
		{FIELDS_NEAR}
		E.SetGuide("test/fieldsnear"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		look()
		local P = HopHopQuest.NextStop.Places
		local function zone(guide)
			for _, p in ipairs(P.Build(nil, guide)) do
				if p.id == "zone:9002" then return {{ x = p.x, y = p.y, secs = p.tripSecs, via = p.viaGuide or false }} end
			end
		end
		local wp, secs = E.GetWaypoint(), HopHopQuest.TravelCost(nil, E.GetWaypoint())
		emit({{ hub = zone(nil), near = zone({{ map = 9002, x = 25, y = 70, secs = 100 }}), far = zone({{ map = 9002, x = 25, y = 70, secs = 99999 }}),
			elsewhere = zone({{ map = 9003, x = 25, y = 70, secs = 100 }}), guideSecs = secs }})"#
	));
	// No guide, a guide point that is dearer than the hub, or one in another zone: the richest hub (Scout Merrow, 60, 40).
	for key in ["hub", "far", "elsewhere"] {
		assert_eq!(out[key]["via"], false, "{key}: {out}");
		assert_eq!((out[key]["x"].as_f64(), out[key]["y"].as_f64()), (Some(60.0), Some(40.0)), "{key}: {out}");
	}
	// The guide's point in the zone, nearer than the hub: its place and its seconds.
	assert_eq!(out["near"]["via"], true, "{out}");
	assert_eq!((out["near"]["x"].as_f64(), out["near"]["y"].as_f64()), (Some(25.0), Some(70.0)), "{out}");
	assert_eq!(out["near"]["secs"].as_f64(), Some(100.0), "{out}");
	assert!(out["guideSecs"].as_f64().unwrap() < out["hub"]["secs"].as_f64().unwrap(), "the test point is nearer than the hub: {out}");
}

#[test]
fn go_keeps_the_arrow_on_the_guide_when_its_own_arrow_already_leads_into_the_zone() {
	let out = run(&format!(
		r#"
		{FIELDS_NEAR}
		E.SetGuide("test/fieldsnear"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		look()
		local c = card()
		local ok = CT.current and CT.current.act.run()
		stub.advance(1)
		local t, wp = HopHopQuest.Nav.GetTarget(), E.GetWaypoint()
		emit({{ title = c and c.title, route = c and c.route, ok = ok, trip = HopHopQuest.Nav.Trip() ~= nil, override = HopHopQuest.Nav.IsOverride(),
			map = t and t.map, x = t and t.x, y = t and t.y, wx = wp and wp.x, wy = wp and wp.y, shown = CT.current ~= nil and CT.current.kind == "nextstop" }})"#
	));
	assert_eq!(out["title"], "Go to Merrow Fields");
	assert_eq!(out["route"], "Nothing near you pays more for the time. The guide's own arrow is on the way in, so Go keeps it.");
	assert_eq!(out["ok"], true);
	assert_eq!(out["trip"], false, "no trip: {out}");
	assert_eq!(out["override"], false, "{out}");
	assert_eq!(out["map"], 9002);
	assert_eq!((out["x"].as_f64(), out["y"].as_f64()), (out["wx"].as_f64(), out["wy"].as_f64()), "the arrow is on the guide's goal: {out}");
	assert_eq!(out["shown"], false, "the card is gone");
}

// A dungeon the character can run for its quests: 120 percent of a level in quests ready, at an entrance in Merrow
// Fields. The dungeon list is the maintainer's: only its three calls are stood in for.
const DUNGEON: &str = r#"
local D = HopHopQuest.Dungeons
D.List = function() return { { key = "tdun", name = "Test Dungeon", kind = "dungeon", minLevel = 18, maxLevel = 26 } } end
D.QuestXP = function(key) return { ready = { from = 20, to = 21.2, levels = 1.2 }, groups = { ready = { n = 5, xp = 99999 } } } end
D.Entrance = function(key) return 9002, 30, 30, "e" end
"#;

#[test]
fn a_dungeon_is_offered_only_to_a_group_of_three_or_when_the_route_takes_dungeons() {
	let out = run(&format!(
		r#"
		{DUNGEON}
		local r = {{}}
		E.SetGuide("test/far"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		look()
		r.alone = card() and card().title
		CT.Hide()
		NSC.Reset()
		GetNumGroupMembers = function() return 3 end
		look()
		r.group = card() and {{ title = card().title, lines = card().lines }}
		CT.Hide()
		NSC.Reset()
		GetNumGroupMembers = function() return 1 end
		HopHopQuest.Set("behavior.dungeons", "run")
		look()
		r.route = card() and card().title
		emit(r)"#
	));
	assert_eq!(out["alone"], "Go to Merrow Fields");
	assert_eq!(out["group"]["title"], "Go do Test Dungeon now");
	let lines = out["group"]["lines"].as_str().unwrap();
	assert!(lines.starts_with("5 quests inside are ready for you. About 120% of a level in "), "{lines}");
	assert!(lines.ends_with(", not counting kills."), "{lines}");
	// The time reads as the toast and the advice lines read it: "40 s" or "6 min", never "40s" or "6m".
	let time = lines.trim_end_matches(", not counting kills.").rsplit(" in ").next().unwrap_or_default();
	assert!(time.ends_with(" s") || time.ends_with(" min"), "{lines}");
	assert_eq!(out["route"], "Go do Test Dungeon now");
}

// With Autopilot's hands off, a dungeon trip is still the group's choice (UI/DungeonOffer.lua, fork.dungeonOffer): the
// card asks for it, and the trip does not start by itself. With the switch off, the trip goes by itself as before.
#[test]
fn with_autopilot_hands_off_a_dungeon_for_the_group_is_asked_on_the_card_and_never_goes_by_itself() {
	let out = run(&format!(
		r#"
		{DUNGEON}
		local r = {{}}
		E.SetGuide("test/far"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		autoOn(); stub.advance(0.5)
		GetNumGroupMembers = function() return 3 end
		look()
		r.on = {{ card = card() and card().kind or false, title = card() and card().title or false, trip = HopHopQuest.Nav.Trip() ~= nil }}
		CT.Hide()
		NSC.Reset()
		HopHopQuest.Set("fork.dungeonOffer", false)
		look()
		r.off = {{ card = card() and card().kind or false, trip = HopHopQuest.Nav.Trip() ~= nil }}
		emit(r)"#
	));
	assert_eq!(out["on"], json!({ "card": "nextstop", "title": "Go do Test Dungeon now", "trip": false }), "{out}");
	assert_eq!(out["off"], json!({ "card": "nextstopauto", "trip": true }), "{out}");
}

// The guide first: a finished quest's hand-in far off when Go is pressed (2300 yd), then a goto, in a guide the level-20
// character has outgrown (so the card shows with the guide's arrow in this zone). On the trip, the player walks up to the
// hand-in: the trip waits and the arrow takes it; once it is handed in, the trip goes on.
const HAND_IN: &str = r#"
HopHopQuest.RegisterGuide({ id = "test/hand", pack = "test", title = "Hand", minLevel = 1, maxLevel = 15, steps = {
	{ title = "Far errand", goals = { { t = "turnin", quest = 7201, title = "Far Errand", npc = 5001, npcName = "Marshal Hale", map = 9001, x = 95, y = 10 } } },
	{ title = "Far away", goals = { { t = "goto", map = 9001, x = 95, y = 95, text = "Far camp" } } },
} })
w.accept(7201, {}, "Far Errand"); w.finish(7201)
"#;

fn trip_state() -> &'static str {
	r#"local function trip()
		local t = HopHopQuest.Nav.Trip()
		local wp = E.GetWaypoint()
		return { trip = t and t.name or false, guide = wp and wp.kind or false }
	end"#
}

#[test]
fn on_the_trip_a_hand_in_of_the_guides_on_the_way_comes_first_and_the_trip_goes_on_after_it() {
	let out = run(&format!(
		r#"
		{HAND_IN}
		{}
		local r = {{}}
		E.SetGuide("test/hand"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		HopHopQuest.Set("behavior.stepReorderXp", true); stub.advance(1) -- the order by XP is what puts the hand-in first; Autopilot leaves it off
		look()
		r.card = card() and card().title
		CT.current.act.run()
		stub.advance(1.5)
		r.go = trip()
		w.moveTo(9001, 94.5, 10.5); stub.advance(1.5)
		r.near = trip()
		w.turnIn(7201); stub.fire("QUEST_LOG_UPDATE"); stub.advance(NSC.RESUME_SECS + 2)
		r.after = trip()
		emit(r)"#,
		trip_state()
	));
	assert_eq!(out["card"], "Go to Merrow Fields");
	assert_eq!(out["go"], json!({ "trip": "Scout Merrow", "guide": "turnin" }));
	assert_eq!(out["near"], json!({ "trip": false, "guide": "turnin" }));
	assert_eq!(out["after"], json!({ "trip": "Scout Merrow", "guide": "goto" }));
}

#[test]
fn back_to_the_guide_ends_the_trip_and_it_does_not_come_back() {
	let out = run(&format!(
		r#"
		{HAND_IN}
		{}
		local r = {{}}
		E.SetGuide("test/hand"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		look()
		CT.current.act.run()
		stub.advance(1.5)
		HopHopQuest.Nav.BackToGuide(); stub.advance(1.5)
		w.moveTo(9001, 94.5, 10.5); stub.advance(1.5)
		w.turnIn(7201); stub.fire("QUEST_LOG_UPDATE"); stub.advance(2)
		r.after = trip()
		emit(r)"#,
		trip_state()
	));
	assert_eq!(out["after"], json!({ "trip": false, "guide": "goto" }));
}

#[test]
fn a_finished_hand_in_off_the_way_comes_first_when_its_xp_pays_for_the_detour() {
	// The hand-in is about 85 s out of the way to Merrow Fields. Worth a level's bar of XP, it pays for that at any
	// rate the place has; with no XP figure, only the While-here 20 s count and the trip goes on.
	let script = |xp: &str| {
		format!(
			r#"
		{HAND_IN}
		{}
		GetQuestLogRewardXP = function(q) return {xp} end
		local r = {{}}
		E.SetGuide("test/hand"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		HopHopQuest.Set("behavior.stepReorderXp", true); stub.advance(1) -- the order by XP puts the hand-in first; Autopilot leaves it off
		look()
		CT.current.act.run()
		stub.advance(1.5)
		r.go = trip()
		emit(r)"#,
			trip_state()
		)
	};
	let rich = run(&script("HopHopQuest.Levels.LEVEL_XP[20]"));
	assert_eq!(rich["go"], json!({ "trip": false, "guide": "turnin" }));
	let unknown = run(&script("nil"));
	assert_eq!(unknown["go"], json!({ "trip": "Scout Merrow", "guide": "turnin" }));
}

#[test]
fn the_advisor_says_what_the_guide_says_how_far_and_the_better_way_with_the_places_givers() {
	let out = run(r#"
		HopHopQuest.Set("fork.betterWay", true)
		E.SetGuide("test/far"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		look()
		local a = HopHopQuest.Advice.Last()
		local last = a and { size = a.size, source = a.source, code = a.code, stops = a.stops, guide = a.guide, said = a.said } or false
		local shown = card()
		CT.current.act.run()
		emit({ card = shown, last = last, answer = a and a.answer or false })"#);
	let lines = out["card"]["lines"].as_str().unwrap_or_default();
	// The guide's own arrow leads to the Far Isle camp; the place's best-paying givers follow the place.
	assert!(lines.starts_with("The guide says: Go to Far camp, "), "{lines}");
	// "Better: ..." is the gain, in the success colour (UI/AdviceStyle.lua).
	assert!(lines.contains(" min away. |cff6bd999Better: Merrow Fields, then Scout Merrow, then Farmer Oake|r. 3 quests for your level at Merrow Fields. About "), "{lines}");
	assert_eq!(out["card"]["route"], "Nothing near you pays more for the time.", "{out}");
	assert_eq!(out["last"]["size"], "course", "{out}");
	assert_eq!(out["last"]["source"], "nextstop", "{out}");
	assert_eq!(out["last"]["code"], "nothing", "{out}");
	assert_eq!(out["last"]["guide"], true, "{out}");
	assert_eq!(out["last"]["said"], true, "{out}");
	assert_eq!(out["answer"], "take", "Go: the log says the player took it: {out}");
}

#[test]
fn the_advisors_better_way_names_the_givers_of_the_best_paying_quests_and_why_says_how_much_more_it_pays() {
	let out = run(r#"
		HopHopQuest.Set("fork.betterWay", true)
		local place = { id = 1, name = "Merrow Fields", quests = {
			{ id = 1, xp = 5, giver = { name = "Scout Merrow" } }, { id = 2, xp = 9, giver = { name = "Farmer Bell" } },
			{ id = 3, xp = 7, giver = { name = "Scout Merrow" } }, { id = 4, xp = 6, giver = { name = "Merrow Fields" } },
			{ id = 5, xp = 0, giver = { name = "Grey Giver" } } } }
		local c = NSC.Change({ place = place, rate = 3, reason = HopHopQuest.NextStop.LEAVE }, { rate = 1.5 })
		emit({ stops = c.stops, why = HopHopQuest.Advice.Why(c), code = c.reason.code, ratio = c.reason.ratio })"#);
	assert_eq!(out, json!({ "stops": ["Merrow Fields", "Farmer Bell", "Scout Merrow"], "why": "It pays 2.0 times the XP a minute of staying here.", "code": "pays", "ratio": 2 }));
}

// A flight master's taxi: nothing is told in the air. One look after the landing (FlightHold.SETTLE seconds on) judges
// from the landing spot. With the switch fork.holdOnFlights off, the card shows in flight as before.
#[test]
fn no_card_on_a_flight_and_one_look_after_the_landing_shows_it() {
	let out = run(r#"
		local r = {}
		E.SetGuide("test/far"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		w.onTaxi = true; stub.fire("PLAYER_CONTROL_LOST"); stub.advance(1)
		look()
		r.aloft = card()
		w.onTaxi = false; stub.fire("PLAYER_CONTROL_GAINED"); stub.advance(1)
		r.justLanded = card()
		stub.advance(HopHopQuest.FlightHold.SETTLE + 3)
		r.landed = card() and card().kind
		emit(r)"#);
	assert_eq!(out, json!({ "aloft": false, "justLanded": false, "landed": "nextstop" }));
}

#[test]
fn with_the_flight_switch_off_the_card_shows_in_flight() {
	let out = run(r#"
		E.SetGuide("test/far"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		HopHopQuest.Set("fork.holdOnFlights", false)
		w.onTaxi = true; stub.fire("PLAYER_CONTROL_LOST"); stub.advance(1)
		look()
		emit({ card = card() and card().kind })"#);
	assert_eq!(out["card"], "nextstop");
}

// Dead, in an instance, on a timed quest: no card; the next look after the player is free shows it
// (Core/Busy.lua, fork.holdWhenBusy).
#[test]
fn no_card_while_dead_or_in_an_instance_and_the_next_look_shows_it() {
	let out = run(r#"
		local r = {}
		E.SetGuide("test/far"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		local dead = true
		UnitIsDeadOrGhost = function(unit) return unit == "player" and dead end
		look()
		r.dead = card()
		dead = false
		w.inInstance = true
		look()
		r.instance = card()
		w.inInstance = false
		look()
		r.free = card() and card().kind
		emit(r)"#);
	assert_eq!(out, json!({ "dead": false, "instance": false, "free": "nextstop" }));
}

#[test]
fn with_the_busy_switch_off_the_card_shows_while_dead() {
	let out = run(r#"
		E.SetGuide("test/far"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		HopHopQuest.Set("fork.holdWhenBusy", false)
		UnitIsDeadOrGhost = function(unit) return unit == "player" end
		look()
		emit({ card = card() and card().kind })"#);
	assert_eq!(out["card"], "nextstop");
}

// Marshal Hale's quest 7110 is open again in Hale's Reach, the player's zone: one quest at a hub, near. Merrow Fields,
// far, pays a little more for the minute, but not 1.5 times as much as the hub.
const HALE: &str = r#"
w.completed[7110] = nil
"#;

#[test]
fn a_place_with_one_quest_says_quest_and_not_quests() {
	let out = run(&format!(
		r#"
		{HALE}
		E.SetGuide("test/far"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		look()
		local c = card()
		emit({{ title = c and c.title, lines = c and c.lines }})"#
	));
	assert_eq!(out["title"], "Go to Marshal Hale");
	let lines = out["lines"].as_str().unwrap();
	assert!(lines.starts_with("1 quest for your level at Marshal Hale, in Hale's Reach. About "), "{lines}");
}

// The player's guide plays in Merrow Fields (zone 9002) and fits the level. The near hub in Hale's Reach is no better
// than 1.5 times Merrow Fields, so no card argues against the guide. An outgrown guide gets the card.
#[test]
fn no_card_for_a_place_that_does_not_pay_one_and_a_half_times_the_zone_of_the_open_guide() {
	let out = run(&format!(
		r#"
		{OUTGROWN}
		{FIELDS}
		{HALE}
		local r = {{}}
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		E.SetGuide("test/fields"); stub.advance(1)
		look()
		r.fields, r.zone, r.why = card(), NSC.GuideZone(), HopHopQuest.NextStopLog.Last().why
		E.SetGuide("test/low"); stub.advance(1)
		look()
		r.low, r.lowZone = card() and card().title, NSC.GuideZone()
		emit(r)"#
	));
	assert_eq!(out["zone"], 9002);
	assert_eq!(out["fields"], false);
	assert_eq!(out["why"], "no card: no other zone pays enough more than the open guide's own zone");
	assert_eq!(out["low"], "Go to Marshal Hale");
	assert_eq!(out["lowZone"], Value::Null);
}

// The routing review of 2026-12-02, finding 5: at the open guide's top level (20, the player's level) the guide still
// fits, so its zone comes first, as in its range. Before, neither "the open guide first" nor "the guide for the level
// first" held at the top level, and the near hub in Hale's Reach only had to beat staying.
#[test]
fn at_the_guides_top_level_its_zone_still_comes_first() {
	let out = run(&format!(
		r#"
		{HALE}
		HopHopQuest.RegisterGuide({{ id = "test/fieldstop", pack = "test", title = "Fields top", zone = 9002, minLevel = 15, maxLevel = 20, steps = {{
			{{ title = "Far end", goals = {{ {{ t = "goto", map = 9002, x = 90, y = 90, text = "Far end" }} }} }},
		}} }})
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		E.SetGuide("test/fieldstop"); stub.advance(1)
		look()
		emit({{ level = w.level, card = card() and card().title or false, zone = NSC.GuideZone() or false, why = HopHopQuest.NextStopLog.Last().why }})"#
	));
	assert_eq!(out["level"], 20);
	assert_eq!(out["zone"], 9002, "{out}");
	assert_eq!(out["card"], false, "{out}");
	assert_eq!(out["why"], "no card: no other zone pays enough more than the open guide's own zone", "{out}");
}

// Hands off with Autopilot (Core/Hands.lua, UI/NextStopCard.lua NSC.Auto): the
// card's Go is taken by itself with the same gates, and a notice with Back stands in for the card.
fn hands(guide: &str, softcore: bool) -> Value {
	run(&format!(
		r#"
		{OUTGROWN}
		{FIELDS}
		E.SetGuide("{guide}"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		autoOn(); stub.advance(0.5)
		{hardcore}
		look()
		local c = card()
		stub.advance(1)
		local wp, trip = E.GetWaypoint(), HopHopQuest.Nav.Trip()
		emit({{ card = c and c.kind or false, title = c and c.title, route = c and c.route, act = c and c.act, guide = E.GetGuide().id,
			map = wp and wp.map, trip = trip and trip.name or false, answers = NSC.Answers() }})"#,
		hardcore = if softcore { "" } else { "HopHopQuest.FastestXP.Hardcore = function() return true end" }
	))
}

#[test]
fn with_autopilot_hands_off_the_trip_goes_by_itself_and_the_notice_says_why_with_back() {
	let out = hands("test/fields", true);
	assert_eq!(out["trip"], "Scout Merrow", "the trip started with no press, at the first giver of the place: {out}");
	assert_eq!(out["card"], "nextstopauto", "a notice, not the card: {out}");
	assert_eq!(out["title"], "Heading to Merrow Fields");
	assert_eq!(out["route"], "Nothing near you pays more for the time.", "the card's own words for why");
	assert_eq!(out["act"], "Back");
	assert_eq!(out["answers"][0]["how"], "go", "kept as Go is, so it does not come back: {out}");
}

// The trip by itself has no card to wait: it never starts while the player cannot act, whatever the two hold switches say.
#[test]
fn the_trip_by_itself_waits_while_dead_or_on_a_flight_even_with_the_hold_switches_off() {
	let out = run(&format!(
		r#"
		{OUTGROWN}
		{FIELDS}
		E.SetGuide("test/fields"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		autoOn(); stub.advance(0.5)
		HopHopQuest.Set("fork.holdWhenBusy", false)
		HopHopQuest.Set("fork.holdOnFlights", false)
		local r = {{}}
		local dead = true
		UnitIsDeadOrGhost = function(unit) return unit == "player" and dead end
		look()
		r.dead = {{ card = card() and card().kind or false, trip = HopHopQuest.Nav.Trip() ~= nil }}
		dead = false
		w.onTaxi = true; stub.fire("PLAYER_CONTROL_LOST"); stub.advance(1)
		look()
		r.taxi = {{ card = card() and card().kind or false, trip = HopHopQuest.Nav.Trip() ~= nil }}
		w.onTaxi = false; stub.fire("PLAYER_CONTROL_GAINED"); stub.advance(1)
		look()
		r.free = {{ card = card() and card().kind or false, trip = HopHopQuest.Nav.Trip() ~= nil }}
		emit(r)"#
	));
	assert_eq!(out["dead"], json!({ "card": false, "trip": false }), "{out}");
	assert_eq!(out["taxi"], json!({ "card": false, "trip": false }), "{out}");
	assert_eq!(out["free"], json!({ "card": "nextstopauto", "trip": true }), "{out}");
}

#[test]
fn a_hardcore_character_keeps_the_card() {
	let hardcore = hands("test/fields", false);
	assert_eq!((hardcore["card"].as_str(), hardcore["trip"].clone()), (Some("nextstop"), json!(false)), "Hardcore keeps the card: {hardcore}");
}

#[test]
fn back_on_a_trip_by_itself_hands_the_arrow_to_the_guide_and_the_place_does_not_come_back() {
	let out = run(&format!(
		r#"
		{OUTGROWN}
		{FIELDS}
		E.SetGuide("test/fields"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		autoOn(); stub.advance(0.5)
		look()
		local r = {{ trip = HopHopQuest.Nav.Trip() ~= nil }}
		r.ok = CT.current.act.run(); stub.advance(1)
		r.after = {{ trip = HopHopQuest.Nav.Trip() ~= nil, guide = E.GetGuide().id, card = CT.current and CT.current.kind or false }}
		look(); stub.advance(30); look()
		r.again = {{ trip = HopHopQuest.Nav.Trip() ~= nil, card = CT.current and CT.current.kind or false, how = NSC.Answers()[1].how }}
		emit(r)"#
	));
	assert_eq!(out["trip"], true, "{out}");
	assert_eq!(out["ok"], true, "{out}");
	assert_eq!(out["after"], json!({ "trip": false, "guide": "test/fields", "card": false }), "{out}");
	assert_eq!(out["again"], json!({ "trip": false, "card": false, "how": "back" }), "a Back is the answer for the place: {out}");
}

#[test]
fn a_switch_by_itself_opens_the_guide_for_the_level_and_back_reopens_the_one_it_left() {
	let out = hands("test/low", true);
	assert_eq!(out["guide"], "test/merrow", "the guide for the level opens: {out}");
	assert_eq!(out["card"], "nextstopauto");
	assert_eq!(out["route"], "You have outleveled Low. Opened Merrow, the guide for your level there.", "{out}");
	let back = run(&format!(
		r#"
		{OUTGROWN}
		{FIELDS}
		E.SetGuide("test/far"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		autoOn(); stub.advance(0.5)
		look()
		local r = {{ opened = E.GetGuide().id }}
		r.ok = CT.current.act.run(); stub.advance(1)
		r.back = E.GetGuide().id
		emit(r)"#
	));
	assert_eq!(back["opened"], "test/merrow", "{back}");
	assert_eq!(back["back"], "test/far", "Back reopens the guide the switch left: {back}");
	assert_eq!(back["ok"], true);
}

// A switch from a guide the character outgrew hands over in the same tab, as the end of a guide does, so Autopilot
// leaves no outgrown tabs behind. A full row of tabs never stops it: before, Engine.OpenTab refused a seventh tab, the
// switch fell through to a trip and the outgrown guide stayed open. Back puts the old guide back in that tab.
#[test]
fn a_switch_from_an_outgrown_guide_takes_its_tab_even_with_every_tab_open_and_back_puts_it_back() {
	let play = |extra: &str| {
		run(&format!(
			r#"
		{OUTGROWN}
		{FIELDS}
		E.SetGuide("test/low"); stub.advance(1)
		{extra}
		local function tabs() local n = 0 for _ in pairs(E.TabIds()) do n = n + 1 end return n end
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		autoOn(); stub.advance(0.5)
		local before = tabs()
		look()
		local r = {{ before = before, guide = E.GetGuide().id, tabs = tabs(), low = E.TabIds()["test/low"] or false }}
		if CT.current and CT.current.act then CT.current.act.run() end
		stub.advance(1)
		r.back, r.backTabs = E.GetGuide().id, tabs()
		emit(r)"#
		))
	};
	let one = play("");
	assert_eq!(one["guide"], "test/merrow", "{one}");
	assert_eq!(one["tabs"], one["before"], "the guide for the level took the outgrown guide's tab: {one}");
	assert_eq!(one["low"], false, "{one}");
	assert_eq!(one["back"], "test/low", "{one}");
	assert_eq!(one["backTabs"], one["before"], "Back put the old guide back in the same tab: {one}");
	let full = play(r#"for _, id in ipairs({ "test/far", "test/zone", "test/near", "test/fields", "test/dungeon" }) do E.OpenTab(id, false) end stub.advance(1)"#);
	assert_eq!(full["before"], 6, "{full}");
	assert_eq!(full["guide"], "test/merrow", "a full row of tabs does not stop the switch: {full}");
	assert_eq!(full["tabs"], 6, "{full}");
}

// With Autopilot handing an outgrown guide over by itself (the switch with its notice and Back), the guide window's
// outleveled banner (Jump or Stay) is a question Autopilot already answers, so it stays quiet. Without Autopilot, or
// on Hardcore (the card asks there), the banner is as it was.
#[test]
fn with_autopilot_the_outleveled_banner_asks_nothing_it_already_answers() {
	let play = |extra: &str| {
		run(&format!(
			r#"
		{OUTGROWN}
		HopHopQuest.Set("ui.outlevelNotice", true)
		{extra}
		E.SetGuide("test/low"); stub.advance(1)
		local kind = HopHopQuest.UI.GuideFrame.BannerNotice()
		emit({{ kind = kind or false, guide = E.GetGuide().id }})"#
		))
	};
	let plain = play("");
	assert_eq!(plain["kind"], "outlevel", "without Autopilot the banner asks: {plain}");
	let auto = play(r#"HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1); autoOn()"#);
	assert_eq!(auto["kind"], false, "Autopilot answers it: {auto}");
	let hard = play(r#"HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1); autoOn(); HopHopQuest.FastestXP.Hardcore = function() return true end"#);
	assert_eq!(hard["kind"], "outlevel", "Hardcore keeps the question: {hard}");
}

#[test]
fn a_trip_or_a_point_of_the_players_stops_the_trip_by_itself() {
	let out = run(&format!(
		r#"
		{OUTGROWN}
		{FIELDS}
		E.SetGuide("test/fields"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		autoOn(); stub.advance(0.5)
		local t = HopHopQuest.Nav.SetTarget(9001, 50, 50, "My point")
		HopHopQuest.Nav.StartTrip(t, "My point", "Mine")
		look()
		emit({{ trip = HopHopQuest.Nav.Trip() and HopHopQuest.Nav.Trip().name, card = CT.current and CT.current.kind or false }})"#
	));
	assert_eq!(out["trip"], "My point", "the player's trip stays: {out}");
	assert_eq!(out["card"], false, "and nothing is shown over it: {out}");
}

// The pick-ups: Go takes the player to each giver of the hub, holds the arrow there until the quests are taken, and
// goes back to the guide after the last (the report of 2026-11-30: the trip ended on arrival at the first point, with
// no word of the quests, and the card came back for the quests still there).
const GIVERS: &str = r#"
local givers = { ["Scout Merrow"] = { 60, 40, 7101 }, ["Farmer Oake"] = { 61, 41, 7102 }, ["Warden Pell"] = { 62, 40, 7103 } }
local function at()
	local t = HopHopQuest.Nav.Trip()
	return t and t.name or false
end
-- Walk to the stop the trip is at (the Codex's coordinates are in the era frame); -> its name, or false when
-- there is no trip.
local function walk()
	local name = at()
	if not name then return false end
	local g = givers[name]
	local m, x, y = HopHopQuest.Nav.LiveCoords({ map = 9002, x = g[1], y = g[2], f = "e" })
	w.moveTo(m, x, y); stub.advance(2)
	return name
end
local function take(name)
	local q = givers[name][3]
	w.accept(q, { 3 }, "Quest " .. q)
	stub.fire("QUEST_LOG_UPDATE"); stub.advance(2)
end
"#;

#[test]
fn go_walks_to_each_giver_and_holds_the_arrow_there_until_the_quests_are_taken() {
	let out = run(&format!(
		r#"
		{GIVERS}
		local r = {{}}
		E.SetGuide("test/far"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		look()
		CT.current.act.run(); stub.advance(1.5)
		local order = {{}}
		for _ = 1, 5 do
			local name = walk()
			if not name then break end
			order[#order + 1] = name
			r["held" .. #order] = at()
			take(name)
		end
		r.order = order
		r.told = {{}}
		for _, m in ipairs(stub.messages) do
			if m:find("pick up", 1, true) then r.told[#r.told + 1] = m end
		end
		r.after = {{ trip = at(), guide = E.GetWaypoint().kind }}
		emit(r)"#
	));
	let order: Vec<&str> = out["order"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
	let mut sorted = order.clone();
	sorted.sort();
	assert_eq!(sorted, vec!["Farmer Oake", "Scout Merrow", "Warden Pell"], "each giver once: {out}");
	for i in 1..=3 {
		assert_eq!(out[format!("held{i}")], order[i - 1], "the arrow stays at a giver after it arrives: {out}");
	}
	assert_eq!(out["after"], json!({ "trip": false, "guide": "goto" }), "back on the guide after the last pick-up");
	let told = out["told"].as_array().unwrap();
	assert_eq!(told.len(), 3, "one line for each giver says what to pick up: {out}");
	assert!(told[0].as_str().unwrap().contains(&format!("At {}: pick up ", order[0])), "{out}");
	assert!(!told[0].as_str().unwrap().contains("1 quests"), "the line names the quest: {out}");
}

#[test]
fn a_giver_the_player_leaves_without_taking_the_quests_is_not_visited_again() {
	let out = run(&format!(
		r#"
		{GIVERS}
		local r = {{}}
		E.SetGuide("test/far"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		look()
		CT.current.act.run(); stub.advance(1.5)
		local first = walk()
		w.moveTo(9002, 90, 90); stub.advance(3)
		local more = {{}}
		for _ = 1, 4 do
			local name = walk()
			if not name then break end
			more[#more + 1] = name
			w.moveTo(9002, 90, 90); stub.advance(3)
		end
		r.first, r.more = first, more
		emit(r)"#
	));
	let more = out["more"].as_array().unwrap();
	assert!(!more.iter().any(|v| *v == out["first"]), "the giver walked away from is not asked again: {out}");
	assert!(more.len() <= 2, "{out}");
}

#[test]
fn a_quest_taken_since_the_scan_is_not_offered_again() {
	let out = run(r#"
		local P = HopHopQuest.NextStop.Places
		E.SetGuide("test/far"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		look()
		local function zone()
			local places = P.Build()
			for _, p in ipairs(places) do
				if p.name == "Merrow Fields" then return { quests = #p.quests, stops = #P.Stops(p) } end
			end
			return false
		end
		local r = { before = zone() }
		for _, q in ipairs({ 7101, 7102, 7103 }) do w.accept(q, {}, "Quest " .. q) end
		stub.fire("QUEST_LOG_UPDATE")
		r.hub = zone()
		emit(r)"#);
	assert_eq!(out["before"], json!({ "quests": 3, "stops": 3 }));
	assert_eq!(out["hub"], json!({ "quests": 1, "stops": 1 }), "only the quest across the fields is left, and it is the stop: {out}");
}

// The trip by itself walks each giver as Go does (the pick-ups above), holds the arrow there until the quests are
// taken, says what to pick up, and goes back to the guide after the last.
#[test]
fn the_trip_by_itself_walks_each_giver_and_goes_back_to_the_guide_after_the_last() {
	let out = run(&format!(
		r#"
		{GIVERS}
		local r = {{}}
		E.SetGuide("test/far"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		autoOn(); stub.advance(0.5)
		look()
		r.notice = CT.current and CT.current.kind or false
		stub.advance(1.5)
		local order = {{}}
		for _ = 1, 5 do
			local name = walk()
			if not name then break end
			order[#order + 1] = name
			take(name)
		end
		r.order = order
		r.told = 0
		for _, m in ipairs(stub.messages) do
			if m:find("pick up", 1, true) then r.told = r.told + 1 end
		end
		r.after = {{ trip = at(), guide = E.GetWaypoint().kind }}
		emit(r)"#
	));
	assert_eq!(out["notice"], "nextstopauto", "{out}");
	let mut order: Vec<&str> = out["order"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
	order.sort();
	assert_eq!(order, vec!["Farmer Oake", "Scout Merrow", "Warden Pell"], "each giver once: {out}");
	assert_eq!(out["told"], 3, "{out}");
	assert_eq!(out["after"], json!({ "trip": false, "guide": "goto" }), "back on the guide after the last pick-up: {out}");
}

// A holiday's quest (Midsummer, the Lunar Festival) is offered by no planner: its giver stands in the world only while
// the event runs (Lookup.QuestBlock "holiday", the one check of Next stop, the pick-up guides, Lookup and Free mode's
// zone hint). The user's report of 2026-12-02: Next stop sent a level 29 Tauren to the Festival Talespinner in
// Orgrimmar, who was not there. One in the log is the player's own, so it is not blocked.
#[test]
fn a_holiday_quest_is_never_a_reason_to_go() {
	let mut codex = fixture("free-mode.json");
	for id in ["7101", "7102", "7103"] {
		codex["quests"][id]["holiday"] = json!(true);
	}
	let pack = write_codex_pack(&codex, &CodexOpts::default());
	let out = run_with(
		&pack.stub_lua,
		r#"
		local P, Lk = HopHopQuest.NextStop.Places, HopHopQuest.Lookup
		E.SetGuide("test/far"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		look()
		local merrow
		for _, p in ipairs(P.Build()) do
			if p.name == "Merrow Fields" then merrow = { quests = #p.quests, stops = #P.Stops(p) } end
		end
		local p = Lk.PlayerInfo()
		local r = { merrow = merrow or false, card = card(), block = Lk.QuestBlock(HopHopQuest.Codex.Quest(7101), p) or false,
			other = Lk.QuestBlock(HopHopQuest.Codex.Quest(7104), p) or false }
		w.accept(7101, {}, "Quest 7101")
		stub.fire("QUEST_LOG_UPDATE")
		r.inLog = Lk.QuestBlock(HopHopQuest.Codex.Quest(7101), p) or false
		emit(r)"#,
	);
	assert_eq!(out["block"], "holiday", "{out}");
	assert_eq!(out["other"], false, "{out}");
	assert_eq!(out["merrow"], json!({ "quests": 1, "stops": 1 }), "only the quest across the fields counts: {out}");
	assert_eq!(out["inLog"], false, "a holiday quest in the log is the player's own: {out}");
	let lines = out["card"]["lines"].as_str().unwrap_or("");
	assert!(lines.starts_with("1 quest for your level at Merrow Fields"), "{out}");
}

// A dungeon's own quest (the dungeon mark) is no field work for a hub or zone: Lookup.FieldBlock, the one rule of Next stop's
// places and Free mode's zone hint. One that only leads to a dungeon still counts. The friend's report of 2026-12-05: a level
// 13 Hunter was sent to Varimathras in Undercity for The Power to Destroy..., a Ragefire Chasm quest.
#[test]
fn a_dungeons_own_quest_is_no_reason_to_go() {
	let out = run(r#"
		local P = HopHopQuest.NextStop.Places
		E.SetGuide("test/far"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		look()
		local function merrow()
			for _, p in ipairs(P.Build()) do
				if p.name == "Merrow Fields" then return { quests = #p.quests, stops = #P.Stops(p) } end
			end
			return false
		end
		local r = { before = merrow() }
		-- 7101 is a dungeon's own quest, 7102 only leads to one.
		local marks = { [7101] = { key = "tdun" }, [7102] = { key = "tdun", quest = 7110 } }
		HopHopQuest.Dungeons.QuestMark = function(id) return marks[id] end
		P.Reset(); stub.advance(2); look()
		r.after = merrow()
		emit(r)"#);
	let before = out["before"]["quests"].as_i64().unwrap();
	assert_eq!(out["after"]["quests"].as_i64().unwrap(), before - 1, "only the dungeon's own quest leaves the place: {out}");
	assert_eq!(out["after"]["stops"].as_i64().unwrap(), out["before"]["stops"].as_i64().unwrap() - 1, "{out}");
}

// The quest database's own holiday flag counts too (Lookup.Holiday), for a Codex built before the Codex carried it.
#[test]
fn the_quest_databases_holiday_flag_counts_when_the_codex_has_none() {
	let out = run(r#"
		local Lk, Q = HopHopQuest.Lookup, HopHopQuest.QuestDB
		local p = Lk.PlayerInfo()
		local before = Lk.QuestBlock(HopHopQuest.Codex.Quest(7101), p) or false
		Q.IsLoaded = function() return true end
		Q.QuestRecord = function(id) if id == 7101 then return { [Q.F.HOLIDAY] = 341 } end end
		emit({ before = before, after = Lk.QuestBlock(HopHopQuest.Codex.Quest(7101), p) or false,
			other = Lk.QuestBlock(HopHopQuest.Codex.Quest(7102), p) or false })"#);
	assert_eq!(out, json!({ "before": false, "after": "holiday", "other": false }));
}

// The player's Back is a no to every planner's trip (Course.Back), whichever Back it was: the banner's, the arrow's
// menu, the journey's or the notice's. It holds until the level or the zone changes, never for a time alone. The user's report of 2026-12-02:
// a Back on the banner was not heard, and 20 seconds later Next stop sent the arrow to another place.
#[test]
fn a_back_on_the_banner_holds_every_place_until_a_new_level() {
	let out = run(r#"
		E.SetGuide("test/far"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		autoOn(); stub.advance(0.5)
		look()
		local function state()
			local t = HopHopQuest.Nav.Trip()
			local last = HopHopQuest.Course.Last("trip")
			return { trip = t and t.name or false, refused = last and last.result == "refused" or false }
		end
		local r = { first = state() }
		HopHopQuest.Nav.BackToGuide(); stub.advance(1)
		r.back = state()
		-- The place it went to is done, and another one opens: Marshal Hale's quest.
		w.complete({ 7101, 7102, 7103, 7104 })
		w.completed[7110] = nil
		stub.fire("QUEST_LOG_UPDATE")
		stub.advance(610); look(); stub.advance(1)
		r.later = state()
		r.holds = HopHopQuest.Course.BackHolds()
		w.level = 21; stub.fire("PLAYER_LEVEL_UP"); stub.advance(2); look(); stub.advance(1)
		r.level = state()
		emit(r)"#);
	assert_eq!(out["first"]["trip"], "Scout Merrow", "{out}");
	assert_eq!(out["back"]["trip"], false, "{out}");
	assert_eq!(out["later"]["trip"], false, "the Back holds ten minutes on, for another place too: {out}");
	assert_eq!(out["holds"], true, "{out}");
	assert_eq!(out["level"]["trip"], "Marshal Hale", "a new level ends the hold: {out}");
}

// A planner's trip is refused while the Back holds, whoever asks (Course.Move "trip"); the player's own Go is not.
#[test]
fn the_course_refuses_a_planners_trip_after_back_and_never_the_players() {
	let out = run(r#"
		local C = HopHopQuest.Course
		local ran = {}
		C.Back("a test Back")
		local planner = C.Move("trip", "trip", { name = "x" }, "a planner", function() ran.planner = true return true end)
		local player = C.Move("player", "trip", { name = "x" }, "the player's Go", function() ran.player = true return true end)
		emit({ planner = planner, player = player, ran = ran, last = C.Last("trip").result })"#);
	assert_eq!(out, json!({ "planner": false, "player": true, "ran": { "player": true }, "last": "refused" }));
}

// On the trip, a goal of the trip's own quests is the trip's work, not "the guide first": the trip does not let go of
// the arrow for it. And a trip that waited for the guide goes on only while its place still has a quest to take, and
// as the planner's move, not as the player's Go. The report of 2026-12-02: trip, aim, guide, trip in 50 seconds.
#[test]
fn the_trips_own_quest_is_not_the_guide_first_and_a_paused_trip_goes_on_only_for_quests_left() {
	let out = run(r#"
		E.SetGuide("test/far"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		autoOn(); stub.advance(0.5)
		look()
		local real = E.GetWaypoint
		local fake
		E.GetWaypoint = function() return fake or real() end
		local r = { first = HopHopQuest.Nav.Trip() and HopHopQuest.Nav.Trip().name or false }
		-- The arrow's goal is the accept of a quest the trip is for, at the giver the player stands by.
		w.moveTo(9002, 60, 41)
		fake = { kind = "accept", quest = 7101, map = 9002, x = 60, y = 40, label = "Accept Merrow's Errand" }
		stub.advance(2)
		r.own = HopHopQuest.Nav.Trip() ~= nil
		-- A goal of another quest right here: the guide first, the trip waits.
		fake = { kind = "accept", quest = 7999, map = 9002, x = 60, y = 41, label = "Accept another" }
		stub.advance(2)
		r.waits = HopHopQuest.Nav.Trip() ~= nil
		-- Meanwhile every quest of the place is taken; the guide's goal is done.
		for _, q in ipairs({ 7101, 7102, 7103, 7104 }) do w.accept(q, {}, "Quest " .. q) end
		stub.fire("QUEST_LOG_UPDATE")
		fake = nil
		stub.advance(3)
		r.after = HopHopQuest.Nav.Trip() ~= nil
		emit(r)"#);
	assert_eq!(out["first"], "Scout Merrow", "{out}");
	assert_eq!(out["own"], true, "the trip's own quest does not end the trip: {out}");
	assert_eq!(out["waits"], false, "another quest's goal right here comes first: {out}");
	assert_eq!(out["after"], false, "nothing is left at the place, so the trip does not come back: {out}");
}

// A trip that waits for the guide's goal holds no arrow. The Back on the notice of a trip by itself is the player's word
// all the same: it holds every place. And a going on that another planner refuses for now (the reorder holds a step) waits
// on; it goes once the claim ends.
#[test]
fn a_paused_trip_hears_the_notices_back_and_waits_out_another_planners_claim() {
	let out = run(r#"
		local C = HopHopQuest.Course
		local function start()
			E.SetGuide("test/far"); stub.advance(1)
			HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
			autoOn(); stub.advance(0.5)
			look()
		end
		local real = E.GetWaypoint
		local fake
		E.GetWaypoint = function() return fake or real() end
		local r = {}
		start()
		local notice = CT.current
		w.moveTo(9002, 60, 41)
		fake = { kind = "accept", quest = 7999, map = 9002, x = 60, y = 41, label = "Accept another" }
		stub.advance(2)
		r.paused = HopHopQuest.Nav.Trip() == nil
		r.ok = notice.act.run()
		r.holds = C.BackHolds()
		-- Again from the start, with a step the reorder holds when the guide's goal is done.
		NSC.Reset(); C.Clear(); fake = nil; HopHopQuest.Nav.BackToGuide(true); C.Clear()
		w.moveTo(9001, 10, 90)
		start()
		w.moveTo(9002, 60, 41)
		fake = { kind = "accept", quest = 7999, map = 9002, x = 60, y = 41, label = "Accept another" }
		stub.advance(2)
		local pinned = true
		C.Move("reorder", "view", 5, "a test step", function() return true end, function() return pinned end)
		fake = nil
		stub.advance(NSC.RESUME_SECS + 2)
		r.refused = HopHopQuest.Nav.Trip() ~= nil
		-- It waits without asking again at every tick (Course.Blocker): the Course never refused it.
		r.refusals = 0
		for _, e in ipairs(C.Log()) do if e.result == "refused" then r.refusals = r.refusals + 1 end end
		pinned = false
		stub.advance(2)
		r.after = HopHopQuest.Nav.Trip() and HopHopQuest.Nav.Trip().name or false
		emit(r)"#);
	assert_eq!(out["paused"], true, "{out}");
	assert_eq!(out["ok"], true, "{out}");
	assert_eq!(out["holds"], true, "the notice's Back on a paused trip holds: {out}");
	assert_eq!(out["refused"], false, "refused while the reorder holds the arrow: {out}");
	assert_eq!(out["refusals"], 0, "{out}");
	assert_eq!(out["after"], "Scout Merrow", "the trip goes on once the claim ends: {out}");
}

// The plan the player is on (Places.Plan): the open guide's quests from its live step, while it is not outgrown, and the
// log's open quests in the player's zone the guide does not name. A log quest of another zone is not here.
const PLAN_GUIDE: &str = r#"
HopHopQuest.RegisterGuide({ id = "test/plan", pack = "test", title = "Plan", minLevel = 18, maxLevel = 25, steps = {
	{ title = "Far away", goals = { { t = "goto", map = 9003, x = 50, y = 50, text = "Far camp" } } },
	{ title = "Errand", goals = { { t = "accept", quest = 7101, title = "Merrow's Errand", npc = 5101, npcName = "Scout Merrow", map = 9002, x = 60, y = 40 } } },
	{ title = "Errand done", goals = { { t = "turnin", quest = 7101, title = "Merrow's Errand", npc = 5101, npcName = "Scout Merrow", map = 9002, x = 60, y = 40 } } },
} })
"#;

#[test]
fn the_plan_counts_the_guides_quests_from_the_live_step_and_the_logs_quests_here() {
	let out = run(&format!(
		r#"
		{PLAN_GUIDE}
		HopHopQuest.Set("lookup.enabled", true)
		w.completed[7006] = nil; w.completed[7104] = nil
		w.accept(7006, {{}}, "Rat Problem")
		w.accept(7104, {{}}, "Vann's Trail")
		E.SetGuide("test/plan"); stub.advance(1)
		local P = HopHopQuest.NextStop.Places
		local plan = P.Plan(400)
		local r = {{ kind = plan and plan.kind or false, trip = plan and plan.tripSecs, parts = {{}} }}
		for _, q in ipairs(plan and plan.quests or {{}}) do
			r.parts[#r.parts + 1] = q.guide and ("guide:" .. q.count) or ("log:" .. tostring(q.id))
		end
		emit(r)"#
	));
	assert_eq!(out["kind"], "plan", "{out}");
	assert_eq!(out["parts"], json!(["guide:1", "log:7006"]), "the guide's quest, and the log's quest of this zone only: {out}");
	assert_eq!(out["trip"], 400, "{out}");
}

// A dungeon's own quest in the log is no work of the plan either until it is finished: a run inside finishes it. Its hand-in
// still counts (Lookup.DungeonOwn).
#[test]
fn the_plan_leaves_out_a_dungeons_own_quest_in_the_log_until_it_is_finished() {
	let out = run(&format!(
		r#"
		{PLAN_GUIDE}
		HopHopQuest.Set("lookup.enabled", true)
		w.completed[7006] = nil
		w.accept(7006, {{ {{ type = "monster", required = 5 }} }}, "Rat Problem")
		HopHopQuest.Dungeons.QuestMark = function(id) if id == 7006 then return {{ key = "tdun" }} end end
		E.SetGuide("test/plan"); stub.advance(1)
		local P = HopHopQuest.NextStop.Places
		local function parts()
			local out = {{}}
			local plan = P.Plan(400)
			for _, q in ipairs(plan and plan.quests or {{}}) do out[#out + 1] = q.guide and ("guide:" .. q.count) or ("log:" .. tostring(q.id)) end
			return out
		end
		local r = {{ open = parts() }}
		HopHopQuest.Compat.IsQuestReadyForTurnIn = function(id) return id == 7006 end
		r.ready = parts()
		emit(r)"#
	));
	assert_eq!(out["open"], json!(["guide:1"]), "an unfinished dungeon quest is no work here: {out}");
	assert_eq!(out["ready"], json!(["guide:1", "log:7006"]), "its hand-in still counts: {out}");
}

// The open guide is weighed by the yardstick of the guide for the level (Places.LevelGuide): its quests the player can
// take on the way, those it starts or the player carries. A hand-in of a quest given elsewhere (Sample for Helbrim on
// the Barrens guide) is no work of the plan. The real-data evenings: with two yardsticks, the Barrens cleared a guide
// past its top that still paid, and a Tauren at 18 left Silverpine Forest across the sea.
#[test]
fn the_plan_weighs_the_open_guide_by_the_yardstick_of_the_guide_for_the_level() {
	let out = run(r#"
		HopHopQuest.RegisterGuide({ id = "test/plan-yardstick", pack = "test", title = "Plan yardstick", minLevel = 18, maxLevel = 25, steps = {
			{ title = "Far away", goals = { { t = "goto", map = 9003, x = 50, y = 50, text = "Far camp" } } },
			{ title = "Errand", goals = { { t = "accept", quest = 7101, title = "Merrow's Errand", npc = 5101, npcName = "Scout Merrow", map = 9002, x = 60, y = 40 } } },
			{ title = "Errand done", goals = { { t = "turnin", quest = 7101, title = "Merrow's Errand", npc = 5101, npcName = "Scout Merrow", map = 9002, x = 60, y = 40 } } },
			{ title = "Given elsewhere", goals = { { t = "turnin", quest = 7102, title = "A Letter", npc = 5102, npcName = "Courier", map = 9002, x = 62, y = 40 } } },
		} })
		HopHopQuest.Set("lookup.enabled", true)
		E.SetGuide("test/plan-yardstick"); stub.advance(1)
		local plan = HopHopQuest.NextStop.Places.Plan(400)
		local r = { parts = {} }
		for _, q in ipairs(plan and plan.quests or {}) do
			r.parts[#r.parts + 1] = q.guide and ("guide:" .. q.count) or ("log:" .. tostring(q.id))
		end
		emit(r)"#);
	assert_eq!(out["parts"], json!(["guide:1"]), "the quest the guide starts, not the hand-in of one given elsewhere: {out}");
}

// Merrow Fields' quests that count for Next stop: { quests, stops }, or false when Merrow Fields is not a place.
const MERROW: &str = r#"
local P = HopHopQuest.NextStop.Places
function merrow()
	for _, p in ipairs(P.Build()) do
		if p.name == "Merrow Fields" then return { quests = #p.quests, stops = #P.Stops(p) } end
	end
	return false
end
"#;

// A quest no player's recording has shown on Forever yet (the Codex's `unseen`: the Nightmare Incursion missions) is
// offered by no planner (Lookup.PlannerBlock), though Lookup still lists it. The user's report of 2026-12-02: a trip
// to a giver who was not there. One in the log is the player's own.
#[test]
fn an_unseen_quest_is_never_a_reason_to_go() {
	let mut codex = fixture("free-mode.json");
	for id in ["7101", "7102", "7103"] {
		codex["quests"][id]["unseen"] = json!(true);
	}
	let pack = write_codex_pack(&codex, &CodexOpts::default());
	let out = run_with(
		&pack.stub_lua,
		&format!(
			r#"
		{MERROW}
		local Lk = HopHopQuest.Lookup
		E.SetGuide("test/far"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		look()
		local p = Lk.PlayerInfo()
		local q = HopHopQuest.Codex.Quest(7101)
		local r = {{ merrow = merrow(), block = Lk.PlannerBlock(q, p) or false, lookup = Lk.QuestBlock(q, p) or false,
			other = Lk.PlannerBlock(HopHopQuest.Codex.Quest(7104), p) or false }}
		w.accept(7101, {{}}, "Quest 7101")
		stub.fire("QUEST_LOG_UPDATE")
		r.inLog = Lk.PlannerBlock(q, p) or false
		emit(r)"#
		),
	);
	assert_eq!(out, json!({ "merrow": { "quests": 1, "stops": 1 }, "block": "unseen", "lookup": false, "other": false, "inLog": false }), "only the quest across the fields counts: {out}");
}

// A giver the trip reached and the player left with none of its quests taken (not there, or a no) counts for no place
// again at this level (Places.Left): the next look does not send the player back for it. A new level forgets it.
#[test]
fn a_giver_left_with_nothing_taken_counts_for_no_place_again_at_this_level() {
	let out = run(&format!(
		r#"
		{GIVERS}
		{MERROW}
		E.SetGuide("test/far"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		look()
		local r = {{ before = merrow() }}
		CT.current.act.run(); stub.advance(1.5)
		r.first = walk()
		w.moveTo(9002, 90, 90); stub.advance(3)
		HopHopQuest.Nav.BackToGuide(true)
		w.moveTo(9001, 10, 90); stub.advance(1)
		r.after, r.left = merrow(), P.LeftIds()
		w.level = 21
		r.nextLevel = #P.LeftIds()
		emit(r)"#
	));
	// A far zone counts what its trip delivers (the routing review of 2026-12-02, finding 7): the quests of its stops.
	assert_eq!(out["before"], json!({ "quests": 3, "stops": 3 }), "{out}");
	assert_eq!(out["after"], json!({ "quests": 2, "stops": 2 }), "the giver left is not a stop again: {out}");
	assert_eq!(out["left"].as_array().unwrap().len(), 1, "{out}");
	assert_eq!(out["nextLevel"], 0, "a new level forgets it: {out}");
}

// A giver that offers a set of quests one at a time (the Codex's `rotation`) counts once for its set, not once for
// each quest of the set.
#[test]
fn a_givers_rotation_counts_once() {
	let mut codex = fixture("free-mode.json");
	codex["quests"]["7102"]["start"]["npc"] = json!([5101]);
	for id in ["7101", "7102"] {
		codex["quests"][id]["rotation"] = json!("merrow-daily");
	}
	let pack = write_codex_pack(&codex, &CodexOpts::default());
	let out = run_with(
		&pack.stub_lua,
		&format!(
			r#"
		{MERROW}
		E.SetGuide("test/far"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		look()
		emit({{ merrow = merrow() }})"#
		),
	);
	assert_eq!(out["merrow"]["quests"], 2, "Merrow's set counts once: {out}");
}

// The open guide for 15 to 18 at level 20: past its top, not yet outgrown (Engine.OUTGROWN, 3 levels). The guide for
// the level plays in Merrow Fields and names the quests of Scout Merrow's hub. The test pack is the suggestions'
// source, and the guides for every level (GUIDES) are not leveling guides of it.
const PAST: &str = r#"
HopHopQuest.Set("behavior.suggestFrom", "test")
for _, id in ipairs({ "test/far", "test/zone", "test/near" }) do HopHopQuest.Guides.Get(id).category = "Other" end
HopHopQuest.RegisterGuide({ id = "test/past", pack = "test", title = "Hale's Reach", minLevel = 15, maxLevel = 18, steps = {
	{ title = "Far away", goals = { { t = "goto", map = 9003, x = 50, y = 50, text = "Far camp" } } },
} })
HopHopQuest.RegisterGuide({ id = "test/merrowq", pack = "test", title = "Merrow Fields", zone = 9002, minLevel = 19, maxLevel = 23, steps = {
	{ title = "The hub", goals = {
		{ t = "accept", quest = 7101, title = "Merrow's Errand", npc = 5101, npcName = "Scout Merrow", map = 9002, x = 60, y = 40 },
		{ t = "accept", quest = 7102, title = "Oake's Fields", npc = 5102, npcName = "Farmer Oake", map = 9002, x = 61, y = 41 },
		{ t = "accept", quest = 7103, title = "Pell's Watch", npc = 5103, npcName = "Warden Pell", map = 9002, x = 62, y = 40 },
	} },
	{ title = "From afar", goals = {
		{ t = "turnin", quest = 7104, title = "Vann's Trail", npc = 5101, npcName = "Scout Merrow", map = 9002, x = 60, y = 40 },
	} },
} })
"#;

// Past the open guide's top, the guide for the level is weighed before any place in the world (Places.LevelGuide,
// NS.LEVEL). With Autopilot off it is said on the guide window's banner (GUIDE_OUTLEVELED), not on a card, once for
// the level: its close is Stay. The user's report of 2026-12-02: a level 29 in a guide for 24 to 27 was sent to a
// place across the world.
#[test]
fn past_the_guides_top_the_guide_for_the_level_is_suggested_on_the_banner_once_for_the_level() {
	let out = run(&format!(
		r#"
		{PAST}
		local fired = {{}}
		HopHopQuest.On("GUIDE_OUTLEVELED", function(id, to) fired[#fired + 1] = id .. ">" .. tostring(to) end)
		E.SetGuide("test/past"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		look()
		local r = {{ card = card() and card().kind or false, fired = #fired, first = fired[1] or false }}
		stub.advance(NSC.GAP + 1)
		look()
		r.again = #fired
		r.guide = E.GetGuide().id
		emit(r)"#
	));
	assert_eq!(out["card"], false, "no card: the banner says it: {out}");
	assert_eq!(out["first"], "test/past>test/merrowq", "{out}");
	assert_eq!(out["again"], out["fired"], "once for the level: closing it is Stay: {out}");
	assert_eq!(out["guide"], "test/past", "it asks, it does not switch: {out}");
}

// The guide to go on with (Engine.SuggestFor) is the open guide's own next guide when it fits the character's level too,
// though another guide for the level is nearer: the route the guide's author wrote goes on there. The real-data
// evenings: the Durotar guide goes on to Silverpine Forest, and a Tauren at 16 sent to the Barrens next door earned
// 161 to 291 XP a minute against 303 to 443 there.
#[test]
fn the_guide_to_go_on_with_is_the_open_guides_own_next_guide_when_it_fits_the_level() {
	let out = run(&format!(
		r#"
		{PAST}
		HopHopQuest.RegisterGuide({{ id = "test/pastnext", pack = "test", title = "Far Reach", minLevel = 19, maxLevel = 23, steps = {{
			{{ title = "Far camp", goals = {{
				{{ t = "accept", quest = 7105, title = "Far Errand", npc = 5105, npcName = "Ranger Hale", map = 9003, x = 50, y = 50 }},
			}} }},
		}} }})
		HopHopQuest.Guides.Get("test/past").next = "test/pastnext"
		E.SetGuide("test/past"); stub.advance(1)
		emit({{ nearest = HopHopQuest.Guides.Suggest(), goOn = E.SuggestFor(HopHopQuest.Guides.Get("test/past")) }})"#
	));
	assert_eq!(out["nearest"], "test/merrowq", "the nearer guide for the level: {out}");
	assert_eq!(out["goOn"], "test/pastnext", "the open guide's own next guide fits the level too: {out}");
}

// The guide for the level counts the quests it starts and those the player carries. Vann's Trail is only handed in there
// (given elsewhere, as Sample for Helbrim is given in Undercity for the Barrens): it counts once the player has it.
#[test]
fn the_guide_for_the_level_counts_only_the_quests_it_starts_or_the_player_carries() {
	let out = run(&format!(
		r#"
		{PAST}
		E.SetGuide("test/past"); stub.advance(1)
		local P = HopHopQuest.NextStop.Places
		local before = #P.LevelGuide().quests
		stub.world.onQuest(7104, {{ {{ required = 1, fulfilled = 0 }} }}, "Vann's Trail"); stub.fire("QUEST_LOG_UPDATE"); stub.advance(1)
		emit({{ before = before, carried = #P.LevelGuide().quests }})"#
	));
	assert_eq!(out, json!({ "before": 3, "carried": 4 }), "{out}");
}

// With Autopilot on, the guide for the level opens by itself; the notice says the open guide is outleveled, and Back
// opens it again and holds (Course.Back).
#[test]
fn with_autopilot_past_the_guides_top_the_guide_for_the_level_opens_by_itself_and_back_reopens_the_old_one() {
	let out = run(&format!(
		r#"
		{PAST}
		E.SetGuide("test/past"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		autoOn(); stub.advance(0.5)
		look()
		local n = CT.current
		local r = {{ guide = E.GetGuide().id, kind = n and n.kind or false, route = n and n.route or false }}
		if n and n.act then n.act.run() end
		stub.advance(1)
		r.back, r.holds = E.GetGuide().id, HopHopQuest.Course.BackHolds()
		emit(r)"#
	));
	assert_eq!(out["guide"], "test/merrowq", "{out}");
	assert_eq!(out["kind"], "nextstopauto", "{out}");
	assert_eq!(out["route"], "You have outleveled Hale's Reach. Opened Merrow Fields, the guide for your level there.", "{out}");
	assert_eq!(out["back"], "test/past", "{out}");
	assert_eq!(out["holds"], true, "{out}");
}

// The guide that opens at the login (Engine.StartingGuide) is the guide Autopilot would hand over to. A pick the
// character is past (here the quest log's guide, Hale's Reach, 15 to 18 at level 20) opened, and Next stop left it for
// the guide for the level 20 seconds later. With Autopilot handing over, the login opens the guide for the level
// (Places.HandOff, the same rule). Without Autopilot, or on Hardcore, the pick is as it was.
#[test]
fn with_autopilot_the_login_opens_the_guide_it_would_hand_over_to() {
	let out = run(&format!(
		r#"
		{PAST}
		HopHopQuest.Reroute.Start = function() return "test/past" end
		HopHopQuest.Set("fork.firstLoginPick", true)
		local r = {{ plain = E.StartingGuide() }}
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		autoOn(); stub.advance(0.5)
		r.auto = E.StartingGuide()
		HopHopQuest.FastestXP.Hardcore = function() return true end
		r.hard = E.StartingGuide()
		emit(r)"#
	));
	assert_eq!(out["plain"], "test/past", "{out}");
	assert_eq!(out["auto"], "test/merrowq", "{out}");
	assert_eq!(out["hard"], "test/past", "{out}");
}

// The routing review of 2026-12-02, finding 6: the login, the guide end and Next stop hand over by one rule with one
// bar (Places.HandOff). Here the login's pick (Hale's Reach, 15 to 18 at level 20) holds four quests the character
// carries, near where it stands. They pay more than the guide for the level, a trip away in Merrow Fields, so the pick
// stays. Before, the login opened the guide for the level whatever the pick held.
#[test]
fn with_autopilot_the_login_keeps_a_pick_whose_quests_pay_more_than_the_guide_for_the_level() {
	let out = run(&format!(
		r#"
		{PAST}
		HopHopQuest.RegisterGuide({{ id = "test/pasthold", pack = "test", title = "Hale's Reach held", minLevel = 15, maxLevel = 18, steps = {{
			{{ title = "Hand in", goals = {{
				{{ t = "turnin", quest = 7006, title = "Rat Problem", npc = 5001, npcName = "Marshal Hale", map = 9001, x = 12, y = 88 }},
				{{ t = "turnin", quest = 7007, title = "Gnoll Bounty", npc = 5001, npcName = "Marshal Hale", map = 9001, x = 12, y = 88 }},
				{{ t = "turnin", quest = 7008, title = "Snare Check", npc = 5001, npcName = "Marshal Hale", map = 9001, x = 12, y = 88 }},
				{{ t = "turnin", quest = 7009, title = "Tusk Tally", npc = 5001, npcName = "Marshal Hale", map = 9001, x = 12, y = 88 }},
			}} }},
		}} }})
		for _, q in ipairs({{ 7006, 7007, 7008, 7009 }}) do w.onQuest(q, {{ 1 }}) end
		stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.5)
		HopHopQuest.Set("fork.firstLoginPick", true)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		autoOn(); stub.advance(0.5)
		HopHopQuest.Reroute.Start = function() return "test/pasthold" end
		local r = {{ held = E.StartingGuide() }}
		HopHopQuest.Reroute.Start = function() return "test/past" end
		r.empty = E.StartingGuide()
		emit(r)"#
	));
	assert_eq!(out["held"], "test/pasthold", "the pick's own quests pay more: it stays: {out}");
	assert_eq!(out["empty"], "test/merrowq", "a pick with no work left hands over: {out}");
}

// The guide end reads the same rule: with Autopilot, a finished guide whose next guide the character is behind, with no
// work left in it, hands off to the guide for the level. Next stop would leave that next guide 20 seconds later.
#[test]
fn with_autopilot_the_guide_end_hands_off_to_the_guide_for_the_level_past_a_next_guide_with_nothing_left() {
	let play = |auto: bool| {
		run(&format!(
			r#"
		{PAST}
		{HALE}
		HopHopQuest.RegisterGuide({{ id = "test/ends", pack = "test", title = "Ends", minLevel = 10, maxLevel = 17, next = "test/past", steps = {{
			{{ title = "Hand in", goals = {{ {{ t = "turnin", quest = 7110, title = "Hale's Request", npc = 5001, npcName = "Marshal Hale", map = 9001, x = 12, y = 88 }} }} }},
		}} }})
		HopHopQuest.Set("behavior.guideEnd", "continue")
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		{auto}
		w.onQuest(7110, {{ 1 }}); stub.fire("QUEST_LOG_UPDATE")
		E.SetGuide("test/ends"); stub.advance(1)
		w.finish(7110); w.turnIn(7110); stub.advance(2)
		emit({{ guide = E.GetGuide().id }})"#,
			auto = if auto { "autoOn(); stub.advance(0.5)" } else { "" }
		))
	};
	assert_eq!(play(false)["guide"], "test/past", "without Autopilot the guide's own next guide opens");
	assert_eq!(play(true)["guide"], "test/merrowq", "with Autopilot the guide for the level opens");
}

// The shipped Codex can lack its holiday flag (`z`: the play zip takes the release's Codex), and the quest database
// can be off. The addon's own list (Lookup/HolidayQuests.lua, from the shipped quest database) still keeps a holiday
// quest out. Children's Week's 9260 stands at Scout Merrow in a Codex with no flag: it never counts for Merrow Fields.
// The real-data evenings of 2026-12-02 counted it, with Winter Veil's 6961, 6962 and 7023, on the Codex alone.
#[test]
fn a_holiday_quest_of_the_shipped_quest_database_is_never_a_reason_to_go_with_no_codex_flag() {
	let mut codex = fixture("free-mode.json");
	let mut q = codex["quests"]["7101"].clone();
	q["id"] = json!(9260);
	q["title"] = json!("Children's Week");
	codex["quests"]["9260"] = q;
	let pack = write_codex_pack(&codex, &CodexOpts::default());
	let out = run_with(
		&pack.stub_lua,
		&format!(
			r#"
		{MERROW}
		local Lk = HopHopQuest.Lookup
		E.SetGuide("test/far"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		look()
		local listed = {{}}
		for _, id in ipairs({{ 6961, 6962, 7023, 9260, 9263 }}) do listed[#listed + 1] = Lk.Holiday({{ id = id }}) end
		emit({{ merrow = merrow(), flag = HopHopQuest.Codex.Quest(9260).holiday or false, listed = listed,
			loaded = HopHopQuest.QuestDB.IsLoaded(), other = Lk.Holiday(HopHopQuest.Codex.Quest(7101)) }})"#
		),
	);
	assert_eq!(out["flag"], false, "the Codex has no flag: {out}");
	assert_eq!(out["loaded"], false, "the quest database is not loaded: {out}");
	assert_eq!(out["listed"], json!([true, true, true, true, true]), "{out}");
	assert_eq!(out["other"], false, "{out}");
	assert_eq!(out["merrow"], json!({ "quests": 3, "stops": 3 }), "only the quests of the trip's stops count, never a holiday quest: {out}");
}

// An outgrown guide (5 to 15 at level 20) with its arrow next door: the card still names the place, since the card is
// how an outgrown guide hands over. Before, the near arrow kept it quiet (the real-data evenings of 2026-12-02).
#[test]
fn an_outgrown_guides_near_arrow_does_not_keep_the_card_away() {
	let out = run(&format!(
		r#"
		{OUTGROWN}
		HopHopQuest.RegisterGuide({{ id = "test/lownear", pack = "test", title = "Low near", minLevel = 5, maxLevel = 15, steps = {{
			{{ title = "Next door", goals = {{ {{ t = "goto", map = 9001, x = 12, y = 88, text = "Near camp" }} }} }},
		}} }})
		E.SetGuide("test/lownear"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		look()
		emit({{ card = card() and card().title or false }})"#
	));
	assert_eq!(out["card"], "Go to Merrow Fields", "{out}");
}

// One owner for a trip (the routing review of 2026-12-02, findings 1 and 2): a trip by itself ends only by its owner,
// the player's Back or its arrival. A step change (the reorder's step, a goal done on the road) does not end it, and
// its claim lives as long as the trip does, not 60 seconds, so no other planner moves the arrow under it.
#[test]
fn a_trip_by_itself_outlives_a_step_change_and_its_claim_lasts_as_long_as_the_trip() {
	let out = run(&format!(
		r#"
		{OUTGROWN}
		{FIELDS}
		E.SetGuide("test/fields"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		autoOn(); stub.advance(0.5)
		look()
		local function state()
			local h = HopHopQuest.Course.Holder()
			return {{ trip = HopHopQuest.Nav.Trip() ~= nil, holder = h and h.who or false }}
		end
		local r = {{ start = state() }}
		HopHopQuest.Fire("STEP_CHANGED", E.GetStepIndex()); stub.advance(1)
		r.step = state()
		stub.advance(70)
		r.late = state()
		emit(r)"#
	));
	assert_eq!(out["start"], json!({ "trip": true, "holder": "trip" }), "{out}");
	assert_eq!(out["step"], json!({ "trip": true, "holder": "trip" }), "a step change does not end the trip: {out}");
	assert_eq!(out["late"], json!({ "trip": true, "holder": "trip" }), "the claim lives while the trip does: {out}");
}

// The routing report of 2026-12-03 (Orgrimmar): the arrow held a pick-up line and the trip by itself was refused ("held by
// aim"). A refused trip is no answer: nothing is kept, so the place comes back at the next look, after the line.
#[test]
fn a_trip_by_itself_refused_while_the_arrow_holds_a_line_starts_when_the_line_is_done() {
	let out = run(&format!(
		r#"
		{OUTGROWN}
		{FIELDS}
		E.SetGuide("test/fields"); stub.advance(1)
		HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
		autoOn(); stub.advance(0.5)
		local C = HopHopQuest.Course
		C.Move("aim", "aim", "the pick-up line", "took a line", function() return true end, function() return true end)
		look()
		local held = {{ trip = HopHopQuest.Nav.Trip() ~= nil, answers = #NSC.Answers() }}
		C.Move("aim", "aim", nil, "the line is done", function() return true end)
		stub.advance(1)
		look()
		emit({{ held = held, after = {{ trip = HopHopQuest.Nav.Trip() ~= nil, answers = #NSC.Answers() }} }})"#
	));
	assert_eq!(out["held"], json!({ "trip": false, "answers": 0 }), "{out}");
	assert_eq!(out["after"], json!({ "trip": true, "answers": 1 }), "{out}");
}
