//! A pickup of an item no quest of the guide's own step holds (a library book) is soft: the route passes it once
//! later quest work is done or under way, like a vendor stop. The report (a hunter's route through Loch Modan):
//! the book was never looted, yet the pickup counted as done and moved on, so the librarian's hand-in far
//! ahead had no item to take. A later turn-in whose quest asks for the item keeps the pickup hard until the
//! item is in the bags or that quest is handed in (Own.handInsOf in place()). Real Core manifest, stub world.

use forge_addontest::{emitted, Addon, RunAddon, TEST_PACK, TEST_SOURCE};
use serde_json::Value;

// A level-30 Human with The Night Watch (57) at 1 of 15: the route's progress is past the book's step.
const WORLD: &str = r#"
local w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.moveTo(1429, 52, 50)
w.race, w.raceName, w.faction, w.class, w.className = "Human", "Human", "Alliance", "WARRIOR", "Warrior"
w.level = 30
w.onQuest(57, { { type = "monster", required = 15, fulfilled = 1 } })
"#;

// Step 1 loots the book (item 5001, no quest of its own); step 5 hands in quest 700, which asks for it.
const GUIDE: &str = r#"
HopHopQuest.RegisterGuide({ id = "test/lib", pack = "test", title = "Library", faction = "Alliance", minLevel = 25, maxLevel = 32, steps = {
	{ goals = { { t = "collect", item = 5001, itemName = "Old Book", map = 1429, x = 40, y = 40 } } },
	{ goals = { { t = "accept", quest = 57, title = "The Night Watch", qlvl = 26 } } },
	{ goals = { { t = "kill", target = "Skeletal Horror", npc = 202, quest = 57, oi = 1, count = 15, map = 1429, x = 10, y = 90 } } },
	{ goals = { { t = "turnin", quest = 57, title = "The Night Watch" } } },
	{ goals = { { t = "accept", quest = 700, title = "Library Card", npc = 9001, map = 1429, x = 60, y = 60 }, { t = "turnin", quest = 700, title = "Library Card", npc = 9001, map = 1429, x = 60, y = 60 } } },
} })
"#;

// The live step once the guide is open, with `setup` run first. `asks`: whether the quest database says quest 700
// asks for the book (nil answers false, as without a database).
fn live(asks: bool, setup: &str) -> Value {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: WORLD.to_string(),
		addons: vec![Addon::files("HopHopQuest", &["Core/Core.xml", "Quests/QuestDB.lua"])],
		saved: vec![("HopHopQuest".into(), "HopHopQuestDB = { schema = 1, settings = { behavior = { skipGrey = true } } }; HopHopQuestCharDB = nil".into())],
		script: format!(
			r#"{TEST_PACK}
{TEST_SOURCE}
{GUIDE}
E = HopHopQuest.Engine
local Q = HopHopQuest.QuestDB
Q.IsLoaded = function() return true end
Q.Asks = function(q, item) return {asks} and q == 700 and item == 5001 end
stub.login()
stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)
{setup}
E.SetGuide(nil); E.OpenTab("test/lib", true, true); stub.advance(1.5)
emit({{ at = E.GetStepIndex() }})"#
		),
		..Default::default()
	})
	.remove(0)
}

#[test]
fn a_book_pickup_a_later_hand_in_asks_for_holds_the_route_until_the_book_is_in_the_bags() {
	assert_eq!(live(true, "")["at"], 1, "the book is not in the bags: the route holds on its pickup");
}

#[test]
fn a_pickup_nothing_later_asks_for_is_still_passed_with_the_quest_work_done() {
	assert_eq!(live(false, "")["at"], 3, "no hand-in asks for it: the pickup passes like a vendor stop");
}

#[test]
fn the_pickup_passes_once_the_quest_that_asks_for_the_book_is_handed_in() {
	assert_eq!(live(true, "stub.world.complete({ 700 })")["at"], 3, "the hand-in took the book: nothing left to loot");
}
