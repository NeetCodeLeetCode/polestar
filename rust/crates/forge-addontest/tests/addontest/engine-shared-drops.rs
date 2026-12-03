//! An item objective is worked wherever any of its droppers stands (addon/Polestar/Core/Engine.lua, Own.objectiveGoal).
//! The report of 2026-12-03: Savannah Prowlers drop Savannah Lion Tusks for a quest in the log, but the work line of
//! the tusks stood at the first dropper of the list, a far camp, so the line never showed beside the prowlers the player
//! was killing. Real Core manifest, stub world, a quest database built from the fixture plus one quest.

use forge_addontest::questdb::{build_db, data_with, QuestDb};
use forge_addontest::{emitted, Addon, RunAddon, TEST_PACK, TEST_SOURCE};
use serde_json::{json, Value};

const WORLD: &str = r#"
local w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.level = 5
w.zone, w.subzone = "Elwynn Forest", ""
w.moveTo(1429, 47.6, 35.5)
w.titles[7] = "Kobold Camp Cleanup"
w.titles[9600] = "Tusks"
"#;

// Step 1 (live): kill the vermin for quest 7, their camp at 47.6,35.1. Quest 9600 is in the log and no step works it.
const GUIDE: &str = r#"
Polestar.RegisterGuide({
	id = "test/shared", pack = "test", title = "Shared", minLevel = 1, maxLevel = 10,
	steps = {
		{ title = "Kobolds", goals = { { t = "kill", target = "Kobold Vermin", npc = 6, count = 10, quest = 7, oi = 1, map = 1429, x = 47.6, y = 35.1 } } },
		{ title = "End", goals = { { t = "level", level = 6 } } },
	},
})
"#;

const HELPERS: &str = r#"
E = Polestar.Engine
function flush() stub.advance(0.25) end
-- Every line shown, in order: "step:index:yards ...".
function lines()
	local out = {}
	for _, v in ipairs(E.GetWhileHereList()) do out[#out + 1] = v.step .. ":" .. v.index end
	return table.concat(out, " ")
end
"#;

// The tusk (item 9601) drops from the Far Lion (npc 9701, a camp at 20,60, far from the player) at 60 percent and from the
// Kobold Vermin (npc 6, the live step's camp) at 55 percent: the best chance comes first, so the far camp led the list.
fn tusks() -> QuestDb {
	let data = data_with(|files| {
		files.get_mut("npcs.json").unwrap()["9701"] = json!({ "id": 9701, "name": "Far Lion", "level": 5, "faction": null, "spawns": { "1429": { "f": "e", "pts": [[20.0, 60.0], [21.0, 61.0]] } } });
		files.get_mut("items.json").unwrap()["9601"] = json!({ "id": 9601, "name": "Lion Tusk", "drops": { "npc": { "9701": 60, "6": 55 }, "object": {} }, "vendors": [] });
		files.get_mut("items.json").unwrap()["9602"] = json!({ "id": 9602, "name": "Lion Mane", "drops": { "npc": { "9701": 60 }, "object": {} }, "vendors": [] });
		files.get_mut("quests.json").unwrap()["9610"] = json!({
			"id": 9610, "title": "Manes", "level": 5, "minLevel": 1, "races": null, "classes": null,
			"start": { "npc": [197], "object": [], "item": [] }, "end": { "npc": [197], "object": [] },
			"pre": [], "excl": [], "next": null,
			"objectives": [{ "type": "item", "id": 9602, "count": 4, "text": "Lion Mane" }],
			"objectiveText": "", "zone": 1429, "xp": null, "skill": null, "event": null, "source": ["fixture"]
		});
		files.get_mut("quests.json").unwrap()["9600"] = json!({
			"id": 9600, "title": "Tusks", "level": 5, "minLevel": 1, "races": null, "classes": null,
			"start": { "npc": [197], "object": [], "item": [] }, "end": { "npc": [197], "object": [] },
			"pre": [], "excl": [], "next": null,
			"objectives": [{ "type": "item", "id": 9601, "count": 5, "text": "Lion Tusk" }],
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
		saved: vec![("Polestar".into(), r#"PolestarCharDB = { schema = 1, guide = "test/shared" }"#.into())],
		script: [TEST_PACK, TEST_SOURCE, GUIDE, HELPERS, "stub.login()", r#"stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)"#, script].join("\n"),
		..Default::default()
	})
}

const SETUP: &str = r#"
Polestar.Set("behavior.whileHereRadius", 60)
stub.world.accept(7, { 10 })
stub.world.accept(9600, { { text = "Lion Tusk: 3/5", type = "item", required = 5, fulfilled = 3 } })
stub.advance(0.6)
"#;

// The rule: the tusks are a line beside the vermin the player works for another quest, though the first dropper of
// the list stands far away. Off-route work lines are step -4 (Own.OFF_STEP), their index quest * 100 + line.
#[test]
fn an_item_objective_shows_where_any_dropper_stands_not_only_the_first_of_the_list() {
	let db = tusks();
	let out = run(&db, &format!("{SETUP}\nemit(lines())"));
	assert_eq!(out, vec![json!("-4:960001")], "the tusk line beside the vermin camp");
}

// The routing report says, for each open objective of the log, whether it shares a creature with the arrow's goal and
// why its line shows or not (the user's words, 2026-12-03: "if we can't find that info in the logs we should start
// including it"). The tusks share the vermin and show; the manes come from the far lion alone and stand over the radius.
#[test]
fn the_routing_report_says_which_log_objectives_share_a_creature_with_the_goal_and_why_each_shows_or_not() {
	let db = tusks();
	let out = run(
		&db,
		&format!(
			r#"{SETUP}
			stub.world.accept(9610, {{ {{ text = "Lion Mane: 0/4", type = "item", required = 4, fulfilled = 0 }} }}, "Manes")
			stub.advance(0.6)
			local out = {{}}
			-- Only the Shared work section: the On the way section also lists quest 96xx lines.
			local inShared = false
			for _, l in ipairs(Polestar.UI.RoutingReport.Lines()) do
				if l:find("^Shared work") then inShared = true elseif l:find("^%S") then inShared = false end
				if inShared and (l:find("^Shared work") or l:find("^  quest 96")) then out[#out + 1] = l end
			end
			emit(out)"#
		),
	);
	let lines: Vec<&str> = out[0].as_array().unwrap().iter().map(|l| l.as_str().unwrap()).collect();
	assert!(lines[0].starts_with("Shared work: the arrow's goal is Kill Kobold Vermin") && lines[0].contains("its creatures: Kobold Vermin"), "{lines:?}");
	let tusks = lines.iter().find(|l| l.contains("quest 9600")).expect("the tusks row");
	assert!(tusks.contains("shares Kobold Vermin with the goal") && tusks.contains("shown, on the way"), "{tusks}");
	let manes = lines.iter().find(|l| l.contains("quest 9610")).expect("the manes row");
	assert!(manes.contains("shares no creature with the goal") && manes.contains("over the radius of 60 yd"), "{manes}");
}
