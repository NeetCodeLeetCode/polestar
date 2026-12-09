//! A kill, tame or use objective that several creatures count for (Kodo Roundup, #1614: an Aged, a Dying or an Ancient Kodo)
//! is worked at every one of them (addon/HopHopQuest/Core/Engine.lua, Own.goalNpcs: the one rule). The report of 2026-12-05:
//! HopHopQuest marked only the Aged Kodo, and its routing report's shared-work line named the Aged Kodo alone. Real Core
//! manifest, stub world, a quest database built from the fixture plus one quest whose line credits three creatures.

use forge_addontest::questdb::{build_db, data_with, QuestDb};
use forge_addontest::{emitted, Addon, RunAddon, TEST_PACK, TEST_SOURCE};
use serde_json::{json, Value};

const WORLD: &str = r#"
local w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.level = 5
w.zone, w.subzone = "Elwynn Forest", ""
w.moveTo(1429, 45.2, 30.2)
w.titles[5561] = "Kodo Roundup"
"#;

// Step 1 (live), as Kodo Roundup's: use an item on the creatures (no quest), then talk to the tamed one (quest 5561 line 1).
const GUIDE: &str = r#"
HopHopQuest.RegisterGuide({
	id = "test/credit", pack = "test", title = "Credit", minLevel = 1, maxLevel = 10,
	steps = {
		{ title = "Tame", goals = {
			{ t = "use", item = 13892, itemName = "Kodo Kombobulator", map = 1429, x = 45, y = 30, fromNpcs = { { npc = 6, npcName = "Kobold Vermin" }, { npc = 40, npcName = "Kobold Miner" }, { npc = 299, npcName = "Young Wolf" } } },
			{ t = "talk", quest = 5561, oi = 1, npc = 6, npcName = "Kobold Vermin", map = 1429, x = 60, y = 60 },
		} },
		{ title = "Ears", goals = { { t = "collect", item = 750, itemName = "Tough Wolf Meat", quest = 1366, oi = 1, count = 15, map = 1429, x = 45, y = 30,
			fromNpcs = { { npc = 40, npcName = "Kobold Miner" }, { npc = 299, npcName = "Young Wolf" } } } } },
		{ title = "End", goals = { { t = "level", level = 6 } } },
	},
})
"#;

const HELPERS: &str = r#"
E = HopHopQuest.Engine
function flush() stub.advance(0.25) end
"#;

// Quest 5561's line 1 is a kill of the Kobold Vermin (npc 6) that the Kobold Miner (40) and the Young Wolf (299) count for.
fn roundup(credit: bool) -> QuestDb {
	let data = data_with(|files| {
		let mut objective = json!({ "type": "kill", "id": 6, "count": 5, "text": "Kobold Vermin" });
		if credit {
			objective["credit"] = json!([6, 40, 299]);
		}
		files.get_mut("quests.json").unwrap()["5561"] = json!({
			"id": 5561, "title": "Kodo Roundup", "level": 5, "minLevel": 1, "races": null, "classes": null,
			"start": { "npc": [197], "object": [], "item": [] }, "end": { "npc": [197], "object": [] },
			"pre": [], "excl": [], "next": null,
			"objectives": [objective],
			"objectiveText": "", "zone": 1429, "xp": null, "skill": null, "event": null, "source": ["fixture"]
		});
	});
	build_db(data.path())
}

fn run(db: &QuestDb, script: &str) -> Vec<Value> {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua", "stub_quests.lua"],
		before: format!("stub.quests.dbFiles = {}\n{WORLD}", db.lua_files()),
		addons: vec![Addon::name("HopHopQuest")],
		saved: vec![("HopHopQuest".into(), r#"HopHopQuestCharDB = { schema = 1, guide = "test/credit" }"#.into())],
		script: [TEST_PACK, TEST_SOURCE, GUIDE, HELPERS, "stub.login()", r#"stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)"#, script].join("\n"),
		..Default::default()
	})
}

const SETUP: &str = r#"
HopHopQuest.Set("behavior.whileHereRadius", 60)
stub.world.accept(5561, { { text = "Kobold Vermin slain: 0/5", type = "monster", required = 5, fulfilled = 0 } })
stub.advance(0.6)
"#;

// The routing report's shared-work section names every creature that counts for the arrow's goal, and says the objective
// of the log shares all three with it.
#[test]
fn the_shared_work_line_names_every_creature_the_goal_counts() {
	let db = roundup(true);
	let out = run(&db, &format!("{SETUP}\nlocal sw = E.SharedWork()\nlocal row = sw.rows[1]\nemit({{ sw.mobs, row and row.shares or false }})"));
	assert_eq!(out[0], json!([["Kobold Vermin", "Kobold Miner", "Young Wolf"], ["Kobold Vermin", "Kobold Miner", "Young Wolf"]]));
}

// The line of an objective in the log (While you're here, off the route) stands at every creature that counts: the player
// is at the Young Wolf's camp, over the radius from the Kobold Vermin's, and the line shows.
#[test]
fn a_line_for_a_credited_objective_shows_at_any_of_its_creatures() {
	let db = roundup(true);
	let out = run(&db, &format!("{SETUP}\nlocal out = {{}}\nfor _, v in ipairs(E.GetWhileHereList()) do out[#out + 1] = v.step .. \":\" .. v.index end\nemit(table.concat(out, \" \"))"));
	assert_eq!(out[0], json!("-4:556101"), "the line beside the wolves");
}

// A pack built before the credit field (the shipped one) lists the line's first creature only. The loaded guide names the
// others (the use goal's `fromNpcs`), and the database reads them from it, so the line still stands at every creature.
#[test]
fn a_pack_without_the_credit_list_reads_the_creatures_from_the_guide() {
	let db = roundup(false);
	let out = run(
		&db,
		&format!(
			"{SETUP}\nlocal out = {{}}\nfor _, v in ipairs(E.GetWhileHereList()) do out[#out + 1] = v.step .. \":\" .. v.index end\nemit(table.concat(out, \" \"))\nemit(HopHopQuest.QuestDB.ObjectiveNpcs(5561, 1))"
		),
	);
	assert_eq!(out[0], json!("-4:556101"), "the line beside the wolves");
	assert_eq!(out[1], json!([6, 40, 299]), "the pack's target first, then the guide's creatures");
}

// Nameplates, the skull and the quest tracker read the same list: the Young Wolf and the Kobold Miner count though the pack
// names only the Kobold Vermin.
#[test]
fn the_quest_marks_read_the_guides_creatures_when_the_pack_has_one_target() {
	let db = roundup(false);
	let out = run(
		&db,
		&format!("{SETUP}\nlocal Q = HopHopQuest.QuestDB\nemit({{ Q.ObjectivesForNpc(6) ~= nil, Q.ObjectivesForNpc(40) ~= nil, Q.ObjectivesForNpc(299) ~= nil, Q.ObjectivesForNpc(196) ~= nil }})"),
	);
	assert_eq!(out[0], json!([true, true, true, false]));
}

// Centaur Bounty: the pack keeps the eight best droppers of the Centaur Ear (here the Kobold Vermin alone), and the guide's
// collect goal names the tribe the route works. That tribe gets the loot mark too.
#[test]
fn an_item_line_marks_the_creatures_the_guide_names_beside_the_packs_droppers() {
	let data = data_with(|files| {
		files.get_mut("quests.json").unwrap()["1366"] = json!({
			"id": 1366, "title": "Centaur Bounty", "level": 5, "minLevel": 1, "races": null, "classes": null,
			"start": { "npc": [197], "object": [], "item": [] }, "end": { "npc": [197], "object": [] },
			"pre": [], "excl": [], "next": null,
			"objectives": [{ "type": "item", "id": 750, "count": 15, "text": "Tough Wolf Meat" }],
			"objectiveText": "", "zone": 1429, "xp": null, "skill": null, "event": null, "source": ["fixture"]
		});
	});
	let db = build_db(data.path());
	let script = r#"
stub.world.titles[1366] = "Centaur Bounty"
stub.world.accept(1366, { { text = "Tough Wolf Meat: 0/15", type = "item", required = 15 } })
stub.advance(0.6)
local Q = HopHopQuest.QuestDB
emit({ Q.ItemExtraNpcs(1366, 1), Q.ObjectivesForNpc(40) ~= nil, Q.ObjectivesForNpc(299) ~= nil, Q.ObjectivesForNpc(196) ~= nil })
"#;
	let out = run(&db, script);
	assert_eq!(out[0], json!([[40, 299], true, true, false]));
}

// Claim Rackmore's Treasure: the pack keeps the Golden Key's best eight droppers and the Codex lists ten, so the Slitherblade Sea
// Witch is a source only there. A Codex that is loaded adds its droppers to the line's creatures. (Centaur Bounty: the pack keeps the eight best droppers of the Centaur Ear (here the Kobold Vermin alone), and the guide's
// collect goal names the tribe the route works. That tribe gets the loot mark too.
#[test]
fn an_item_line_marks_the_codexs_droppers_past_the_packs_eight_too() {
	let data = data_with(|files| {
		files.get_mut("quests.json").unwrap()["1366"] = json!({
			"id": 1366, "title": "Centaur Bounty", "level": 5, "minLevel": 1, "races": null, "classes": null,
			"start": { "npc": [197], "object": [], "item": [] }, "end": { "npc": [197], "object": [] },
			"pre": [], "excl": [], "next": null,
			"objectives": [{ "type": "item", "id": 750, "count": 15, "text": "Tough Wolf Meat" }],
			"objectiveText": "", "zone": 1429, "xp": null, "skill": null, "event": null, "source": ["fixture"]
		});
	});
	let db = build_db(data.path());
	let script = r#"
HopHopQuest.Codex.IsLoaded = function() return true end
HopHopQuest.Codex.Item = function(id) if id == 750 then return { sources = { { type = "drop", npc = 7777 }, { type = "drop", npc = 7778, instance = true }, { type = "world" } } } end end
stub.world.titles[1366] = "Centaur Bounty"
stub.world.accept(1366, { { text = "Tough Wolf Meat: 0/15", type = "item", required = 15 } })
stub.advance(0.6)
local Q = HopHopQuest.QuestDB
emit({ Q.ItemExtraNpcs(1366, 1), Q.ObjectivesForNpc(7777) ~= nil, Q.ObjectivesForNpc(7778) ~= nil })
"#;
	let out = run(&db, script);
	assert_eq!(out[0], json!([[40, 299, 7777], true, false]), "the Codex's drop source counts; a dungeon one and a world line do not");
}

// One list per objective line (QuestDB.LineCreatures): the nameplate index, the work line of Engine's here-planner and the line's
// own list name the same creatures, for a kill line and an item line alike, with the Codex loaded or not.
#[test]
fn every_reader_of_an_objective_lines_creatures_names_the_same_ones() {
	let data = data_with(|files| {
		files.get_mut("quests.json").unwrap()["1366"] = json!({
			"id": 1366, "title": "Centaur Bounty", "level": 5, "minLevel": 1, "races": null, "classes": null,
			"start": { "npc": [197], "object": [], "item": [] }, "end": { "npc": [197], "object": [] },
			"pre": [], "excl": [], "next": null,
			"objectives": [{ "type": "item", "id": 750, "count": 15, "text": "Tough Wolf Meat" }],
			"objectiveText": "", "zone": 1429, "xp": null, "skill": null, "event": null, "source": ["fixture"]
		});
	});
	let db = build_db(data.path());
	let script = r#"
HopHopQuest.Codex.IsLoaded = function() return true end
HopHopQuest.Codex.Item = function(id) if id == 750 then return { sources = { { type = "drop", npc = 7777 } } } end end
stub.world.titles[1366] = "Centaur Bounty"
stub.world.accept(1366, { { text = "Tough Wolf Meat: 0/15", type = "item", required = 15 } })
stub.advance(0.6)
local Q = HopHopQuest.QuestDB
local line = Q.LineCreatures(1366, 1)
local indexed = {}
for _, id in ipairs(line) do indexed[#indexed + 1] = Q.ObjectivesForNpc(id) ~= nil end
local item = Q.ItemCreatures(750, 1366, 1)
local bare = Q.ItemCreatures(750)
emit({ line = line, same = table.concat(line, ",") == table.concat(item, ","), indexed = indexed, bareIsPrefix = #bare <= #line, kill = #Q.LineCreatures(5561, 1) })
"#;
	let out = run(&db, script);
	let line = out[0]["line"].as_array().unwrap();
	for extra in [40, 299, 7777] {
		assert!(line.contains(&json!(extra)), "the line lists {extra}: {line:?}");
	}
	assert_eq!(out[0]["same"], true, "the item line's list is the item's list for that line");
	assert!(out[0]["indexed"].as_array().unwrap().iter().all(|v| v == &json!(true)), "the nameplate index marks every creature of the list: {}", out[0]["indexed"]);
	assert_eq!(out[0]["bareIsPrefix"], true);
}
