//! The first-login pick of a character that has played (addon/HopHopQuest/Core/Reroute.lua): a first install on a
//! level 34 opens the leveling guide that holds the most of its log quests, in reach of its level, instead of the
//! race's first guide caught up from there. A guide it has outgrown is not in reach. With fewer than three of one
//! guide's quests in the log, a character past its race's first guide with a log quest of a guide it outgrew opens the
//! guide for its level (the catch-up from the first guide would stop in that outgrown guide, for a finished quest of the
//! log); else the addon's own pick stands. The switch fork.firstLoginPick (My features) off: the addon's own pick.
//! Real Core manifest, stub world.

use forge_addontest::{emitted, Addon, RunAddon, TEST_PACK, TEST_SOURCE};
use serde_json::{json, Value};

const WORLD: &str = r#"
local w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.moveTo(1429, 50, 50)
w.race, w.raceName, w.faction, w.class, w.className = "Human", "Human", "Alliance", "WARLOCK", "Warlock"
w.level = LEVEL
w.complete({ 101 })
"#;

// test/first: the race's first guide, one quest of it done (the catch-up starts there). test/old (20-25): outgrown at
// 34. test/hills (30-33): where the character was. test/thorn (33-36): the guide for the level.
const GUIDES: &str = r#"
local function guide(id, lo, hi, quests)
	local steps = {}
	for _, q in ipairs(quests) do
		steps[#steps + 1] = { goals = { { t = "accept", quest = q, title = "Quest " .. q, qlvl = lo } } }
		steps[#steps + 1] = { goals = { { t = "turnin", quest = q, title = "Quest " .. q } } }
	end
	HopHopQuest.RegisterGuide({ id = id, pack = "test", title = id, faction = "Alliance", minLevel = lo, maxLevel = hi, steps = steps })
end
guide("test/first", 1, 10, { 101, 102 })
guide("test/old", 20, 25, { 201, 202, 203, 204, 205 })
guide("test/hills", 30, 33, { 301, 302, 303, 304, 305 })
guide("test/thorn", 33, 36, { 401, 402, 403 })
"#;

// A first install: no saved variables (Skip grey quests on), the login picks the guide.
fn first_login(log: &[u32]) -> Value {
	first_login_at(34, log)
}

fn first_login_at(level: u32, log: &[u32]) -> Value {
	first_login_then(level, log, "")
}

// The same, with `then` run after the login and before the pick is read.
fn first_login_then(level: u32, log: &[u32], then: &str) -> Value {
	let held: String = log.iter().map(|q| format!("stub.world.onQuest({q}, {{ {{ required = 5 }} }})\n")).collect();
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: format!("LEVEL = {level}\n{WORLD}{held}"),
		addons: vec![Addon::files("HopHopQuest", &["Core/Core.xml"])],
		script: format!(
			r#"{TEST_PACK}
{TEST_SOURCE}
{GUIDES}
E = HopHopQuest.Engine
stub.login()
stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)
{then}
local starts = {{}}
for i, e in ipairs(HopHopQuest.Reroute.Starts(HopHopQuest.Compat.GetPlayerInfo(), E, HopHopQuest.Guides)) do starts[i] = e.id .. ":" .. e.held end
emit({{ opened = E.GetGuide() and E.GetGuide().id or false, start = E.StartingGuide(), starts = starts }})"#
		),
		..Default::default()
	})
	.remove(0)
}

#[test]
fn a_first_install_goes_on_in_the_guide_that_holds_its_log_quests() {
	// Three of Hills's quests and four of an outgrown guide's in the log, one of the level's guide.
	let out = first_login(&[301, 302, 303, 201, 202, 203, 204, 401]);
	assert_eq!(out["opened"], "test/hills");
	assert_eq!(out["start"], "test/hills");
	// The outgrown guides (the old one, the first one) are not in reach.
	assert_eq!(out["starts"], json!(["test/hills:3", "test/thorn:1"]));
}

#[test]
fn with_fewer_than_three_of_one_guides_quests_in_the_log_a_character_past_its_first_guide_opens_the_guide_for_its_level() {
	// Two of Hills's quests, one of the level's guide, and a finished one of the outgrown guide: the catch-up from the
	// first guide would stop there, for its hand-in.
	let out = first_login(&[301, 302, 401, 201]);
	assert_eq!(out["opened"], "test/thorn", "the guide for level 34, not the race's first guide caught up from there");
	assert_eq!(out["start"], "test/thorn");
}

#[test]
fn past_its_first_guide_with_no_log_quest_of_an_outgrown_guide_the_addons_own_pick_and_its_catch_up_stand() {
	// Two of Hills's quests and one of the level's guide: the catch-up from the first guide stops nowhere on the way.
	let out = first_login(&[301, 302, 401]);
	assert_eq!(out["start"], "test/first", "the race's first guide, caught up from there");
}

#[test]
fn a_character_still_in_reach_of_its_first_guide_keeps_the_addons_own_pick() {
	// Level 11: the first guide (1-10) is not outgrown until 13.
	let out = first_login_at(11, &[102]);
	assert_eq!(out["opened"], "test/first", "the race's first guide, caught up from there");
	assert_eq!(out["start"], "test/first");
}

#[test]
fn with_its_switch_off_the_addons_own_pick_stands() {
	// The log of the first test: Start guide goes back to the race's first guide, caught up from there.
	let out = first_login_then(34, &[301, 302, 303, 201, 202, 203, 204, 401], r#"HopHopQuest.Set("fork.firstLoginPick", false)"#);
	assert_eq!(out["start"], "test/first", "My features > Start where your quest log is, off");
}
