//! The simulated arrow player travels as the character does: its way to the arrow's place is the addon's own travel
//! planner's (tests/lua/arrow_player.lua, travelLeg), from the character's spell book, bags, cooldowns, bind location and
//! flight paths. Each trial plays a two-stop guide of its own on the shipped travel data: the player starts at the first
//! stop and the arrow leads to the second.

use super::engine_scenarios::{play, Scene};
use forge_addontest::TEST_PACK;
use serde_json::Value;

/// A guide of `stops` ({ map, x, y } each) as `test/trip`, one goto step a stop.
fn trip(stops: &[(u32, f64, f64)]) -> String {
	let steps: Vec<String> = stops.iter().map(|(m, x, y)| format!("{{ title = \"Stop\", goals = {{ {{ t = \"goto\", map = {m}, x = {x}, y = {y}, text = \"Stop\" }} }} }}")).collect();
	format!("{TEST_PACK}\nHopHopQuest.RegisterGuide({{ id = \"test/trip\", pack = \"test\", title = \"Trip\", minLevel = 1, maxLevel = 60, steps = {{ {} }} }})\n", steps.join(", "))
}

const ORGRIMMAR: (u32, f64, f64) = (1454, 50.0, 60.0);
const UNDERCITY: (u32, f64, f64) = (1458, 66.0, 38.0);
const MULGORE: (u32, f64, f64) = (1412, 45.0, 60.0);
const MOONGLADE: (u32, f64, f64) = (1450, 56.0, 32.0);
const RAZOR_HILL: (u32, f64, f64) = (1411, 51.0, 41.0);
const RATCHET: (u32, f64, f64) = (1413, 62.0, 36.0);

/// The metrics of a run of the guide by a Horde character of a class at a level. `opts`: more options of ARROW.run;
/// `lua`: run before the guide opens.
fn go(class: &'static str, level: u32, stops: &[(u32, f64, f64)], opts: &str, lua: &str) -> Value {
	let mut s = Scene::new("Horde", "Tauren", class, level, "test/trip");
	s.lua = format!("{}{lua}", trip(stops));
	s.opts = opts.into();
	s.seconds = 3600;
	play(&s)
}

fn bucket(m: &Value, name: &str) -> f64 {
	m["buckets"][name].as_f64().unwrap_or(0.0)
}
fn walked(m: &Value) -> f64 {
	m["buckets"].as_object().map_or(0.0, |b| b.iter().filter(|(k, _)| k.starts_with("walk")).map(|(_, v)| v.as_f64().unwrap_or(0.0)).sum())
}
fn count(m: &Value, k: &str) -> u64 {
	m[k].as_u64().unwrap_or(0)
}

#[test]
fn a_druid_who_knows_teleport_moonglade_casts_it_in_place_of_a_long_walk() {
	let m = go("DRUID", 12, &[MULGORE, MOONGLADE], "", "");
	assert_eq!(count(&m, "teleports"), 1, "teleports: {m}");
	assert!(walked(&m) < 300.0, "walked {} s: {:?}", walked(&m), m["buckets"]);
	assert!(bucket(&m, "hearth") >= 10.0, "the cast takes its time: {:?}", m["buckets"]);
	assert!(m["stuck"].is_null(), "stuck: {}", m["stuck"]);
}

#[test]
fn a_druid_below_the_learn_level_walks_to_moonglade() {
	let m = go("DRUID", 9, &[MULGORE, MOONGLADE], "", "");
	assert_eq!(count(&m, "teleports"), 0);
	assert!(walked(&m) > 900.0, "walked {} s: {:?}", walked(&m), m["buckets"]);
}

#[test]
fn a_druid_of_another_class_has_no_teleport_to_moonglade() {
	let m = go("WARRIOR", 30, &[MULGORE, MOONGLADE], "", "");
	assert_eq!(count(&m, "teleports"), 0);
	assert!(walked(&m) > 900.0, "walked {} s: {:?}", walked(&m), m["buckets"]);
}

#[test]
fn a_mage_with_runes_teleports_to_a_city_and_one_without_rides_the_zeppelin() {
	let with = go("MAGE", 25, &[ORGRIMMAR, UNDERCITY], "", "");
	assert_eq!(count(&with, "teleports"), 1, "teleports: {with}");
	assert_eq!(bucket(&with, "boat"), 0.0, "no zeppelin: {:?}", with["buckets"]);
	let without = go("MAGE", 25, &[ORGRIMMAR, UNDERCITY], "runes = 0,", "");
	assert_eq!(count(&without, "teleports"), 0, "no rune, no teleport: {without}");
	assert!(bucket(&without, "boat") > 0.0, "rides the zeppelin: {:?}", without["buckets"]);
}

#[test]
fn a_mage_below_the_learn_level_rides_the_zeppelin() {
	let m = go("MAGE", 15, &[ORGRIMMAR, UNDERCITY], "", "");
	assert_eq!(count(&m, "teleports"), 0);
	assert!(bucket(&m, "boat") > 0.0, "{:?}", m["buckets"]);
}

#[test]
fn a_shaman_recalls_once_and_walks_while_astral_recall_cools_down() {
	// Bound at the Razor Hill inn: from Ratchet the way back to Razor Hill is long, so Astral Recall pays once. A second
	// trip the same way inside its 15 minutes finds it cooling.
	let m = go("SHAMAN", 35, &[RATCHET, RAZOR_HILL, RATCHET, RAZOR_HILL], "bound = \"Razor Hill\",", "");
	assert_eq!(m["teleportsBy"]["556"], 1, "one recall, the second trip finds it cooling and walks: {m}");
	let secs = m["seconds"].as_f64().unwrap_or(0.0);
	assert!(secs < 700.0, "a recall and two walks of about 280 s: {secs} s, {:?}", m["buckets"]);
}

#[test]
fn a_character_that_knows_the_flight_paths_flies_and_one_that_knows_none_walks() {
	let all = "ALLNODES = {}\nfor _, n in ipairs(HopHopQuest.Nav.GetTravelData().taxi) do if n.c == 1 and (n.mask == nil or n.mask == 3 or n.mask == 2) then ALLNODES[#ALLNODES + 1] = n.id end end\n";
	let flies = go("WARRIOR", 30, &[ORGRIMMAR, RATCHET], "known = ALLNODES,", all);
	assert!(count(&flies, "flights") >= 1, "{flies}");
	assert!(bucket(&flies, "flight") > 0.0);
	let walks = go("WARRIOR", 30, &[ORGRIMMAR, RATCHET], "", all);
	assert_eq!(count(&walks, "flights"), 0, "{walks}");
	assert!(walked(&walks) > walked(&flies), "walks {} s against {} s", walked(&walks), walked(&flies));
}

#[test]
fn a_ride_that_outlasts_the_stuck_limit_is_progress() {
	// A flight from a flight master of Orgrimmar to one in the Barrens takes about a minute and a half with no walk
	// before it and a short one after: with a limit of 60 s with nothing done, that is no stuck player.
	let lua = r#"
ALLNODES = {}
local from, to
for _, n in ipairs(HopHopQuest.Nav.GetTravelData().taxi) do
	if n.c == 1 and (n.mask == nil or n.mask == 3 or n.mask == 2) then ALLNODES[#ALLNODES + 1] = n.id end
	if n.map == 1454 then from = from or n end
	if n.map == 1413 then to = to or n end
end
HopHopQuest.RegisterGuide({ id = "test/flight", pack = "test", title = "Flight", minLevel = 1, maxLevel = 60, steps = {
	{ title = "From", goals = { { t = "goto", map = from.map, x = from.x, y = from.y, text = "From" } } },
	{ title = "To", goals = { { t = "goto", map = to.map, x = to.x + 3, y = to.y, text = "To" } } } } })
"#;
	let mut s = Scene::new("Horde", "Tauren", "WARRIOR", 30, "test/flight");
	s.lua = format!("{TEST_PACK}\n{lua}");
	s.opts = "known = ALLNODES, stuckSecs = 60,".into();
	s.seconds = 3600;
	let m = play(&s);
	assert!(count(&m, "flights") >= 1 && bucket(&m, "flight") > 40.0, "{m}");
	assert!(m["stuck"].is_null(), "stuck: {}", m["stuck"]);
}
