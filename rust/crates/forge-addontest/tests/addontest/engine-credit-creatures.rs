//! A kill, tame or use objective that several creatures count for (Kodo Roundup, #1614: an Aged, a Dying or an Ancient Kodo)
//! is worked at every one of them (addon/Polestar/Core/Engine.lua, Own.goalNpcs: the one rule). The report of 2026-12-05:
//! Polestar marked only the Aged Kodo, and its routing report's shared-work line named the Aged Kodo alone. Real Core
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
Polestar.RegisterGuide({
	id = "test/credit", pack = "test", title = "Credit", minLevel = 1, maxLevel = 10,
	steps = {
		{ title = "Tame", goals = {
			{ t = "use", item = 13892, itemName = "Kodo Kombobulator", map = 1429, x = 45, y = 30, fromNpcs = { { npc = 6, npcName = "Kobold Vermin" }, { npc = 40, npcName = "Kobold Miner" }, { npc = 299, npcName = "Young Wolf" } } },
			{ t = "talk", quest = 5561, oi = 1, npc = 6, npcName = "Kobold Vermin", map = 1429, x = 60, y = 60 },
		} },
		{ title = "End", goals = { { t = "level", level = 6 } } },
	},
})
"#;

const HELPERS: &str = r#"
E = Polestar.Engine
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
		addons: vec![Addon::name("Polestar")],
		saved: vec![("Polestar".into(), r#"PolestarCharDB = { schema = 1, guide = "test/credit" }"#.into())],
		script: [TEST_PACK, TEST_SOURCE, GUIDE, HELPERS, "stub.login()", r#"stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)"#, script].join("\n"),
		..Default::default()
	})
}

const SETUP: &str = r#"
Polestar.Set("behavior.whileHereRadius", 60)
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

// Without the credit list the line has only its target's camp: the player stands too far from it for a line (the report
// of 2026-12-05 was this case: only the first creature of three counted).
#[test]
fn without_the_credit_list_only_the_first_creatures_camp_counts() {
	let db = roundup(false);
	let out = run(&db, &format!("{SETUP}\nlocal out = {{}}\nfor _, v in ipairs(E.GetWhileHereList()) do out[#out + 1] = v.step .. \":\" .. v.index end\nemit(table.concat(out, \" \"))"));
	assert_eq!(out[0], json!(""));
}
