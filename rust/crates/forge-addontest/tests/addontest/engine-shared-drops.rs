//! An item objective is worked wherever any of its droppers stands (addon/HopHopQuest/Core/Engine.lua, Own.objectiveGoal).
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
HopHopQuest.RegisterGuide({
	id = "test/shared", pack = "test", title = "Shared", minLevel = 1, maxLevel = 10,
	steps = {
		{ title = "Kobolds", goals = { { t = "kill", target = "Kobold Vermin", npc = 6, count = 10, quest = 7, oi = 1, map = 1429, x = 47.6, y = 35.1 } } },
		{ title = "End", goals = { { t = "level", level = 6 } } },
	},
})
"#;

const HELPERS: &str = r#"
E = HopHopQuest.Engine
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
		addons: vec![Addon::name("HopHopQuest")],
		saved: vec![("HopHopQuest".into(), r#"HopHopQuestCharDB = { schema = 1, guide = "test/shared" }"#.into())],
		script: [TEST_PACK, TEST_SOURCE, GUIDE, HELPERS, "stub.login()", r#"stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)"#, script].join("\n"),
		..Default::default()
	})
}

const SETUP: &str = r#"
HopHopQuest.Set("behavior.whileHereRadius", 60)
stub.world.accept(7, { 10 })
stub.world.accept(9600, { { text = "Lion Tusk: 3/5", type = "item", required = 5, fulfilled = 3 } })
stub.advance(0.6)
-- The report lists quest rows in the On the way section too: read only the lines of the Shared work section.
function sharedSection(keep)
	local out, inShared = {}, false
	for _, l in ipairs(HopHopQuest.UI.RoutingReport.Lines()) do
		if l:find("^Shared work") then inShared = true elseif l:find("^%S") then inShared = false end
		if inShared and keep(l) then out[#out + 1] = l end
	end
	return out
end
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
			out = sharedSection(function(l) return l:find("^Shared work") or l:find("^  quest 96") end)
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

// What the planner does with the tusks. While the live step still has ten vermin to kill, and the vermin drop the tusks,
// the tusks' two units cost no work (Own.hereCovered): the report says so and the arrow takes the line. With the switch
// off (fork.sharedWork) the line costs its whole work. Once the step's kills are done nothing is shared: the line costs
// its work again, and the arrow does not stay at the camp for it.
const SHARED_ROWS: &str = r#"
function sharedRows()
	return sharedSection(function(l) return l:find("^  quest 9600") end)
end
-- The tusks' quest is worth 0.75 percent of a level (3 of the 400 XP of the level), the player stands at the vermin camp.
-- The camp's work costs no walk from inside it (Own.hereWorkPlace), so two units of work (30 s) score 0.75 / (40 / 60):
-- about 1.1, under the release bar of 1.5. At 1 percent the line scored the bar itself and stayed.
GetQuestLogRewardXP = function() return 3 end
stub.world.moveTo(1429, 47.6, 35.1)
function heldQuest() local h = E.HeldLine(); return h and h.quest or false end
function lineSecs() local l = E.RoutingState().aim.last; return l and l.lines[1] and math.floor(l.lines[1].secs + 0.5) or false end
"#;

#[test]
fn work_the_live_steps_kills_also_do_costs_nothing_while_that_goal_is_open() {
	let db = tusks();
	let run_with = |fork_on: bool| {
		run(
			&db,
			&format!(
				"{SETUP}\n{SHARED_ROWS}\nHopHopQuest.Set(\"fork.sharedWork\", {fork_on})\nHopHopQuest.Set(\"behavior.whileHereAim\", true)\nstub.advance(3)\nemit({{ rows = sharedRows(), held = heldQuest(), secs = lineSecs() }})"
			),
		)
	};
	let on = &run_with(true)[0];
	let row = on["rows"][0].as_str().unwrap();
	assert!(row.contains("2 of its units are free beside the goal"), "{on}");
	assert_eq!(on["held"], json!(9600), "the arrow takes the line at once: {on}");
	let off = &run_with(false)[0];
	assert!(!off["rows"][0].as_str().unwrap().contains("free"), "{off}");
	assert_eq!(off["held"], json!(false), "with the switch off the line costs its whole work and is not worth it: {off}");
	// The seconds the path adds count the line's work when nothing is shared: two units at 15 s each, and the walk of
	// the tusks' small camp on top (Own.workSecs, Core/Course/CampModel.lua).
	assert!(off["secs"].as_i64().unwrap() - on["secs"].as_i64().unwrap() >= 30, "{on} {off}");
}

#[test]
fn once_the_goal_is_done_the_shared_line_costs_its_work_again_and_the_arrow_does_not_linger_for_it() {
	let db = tusks();
	let out = run(
		&db,
		&format!(
			"{SETUP}\n{SHARED_ROWS}\nHopHopQuest.Set(\"behavior.whileHereAim\", true)\nstub.advance(3)\nlocal before = heldQuest()\nstub.world.progress(7, 1, 10)\nstub.advance(0.6)\nlocal after = {{}}\nfor _ = 1, 6 do stub.advance(3); after[#after + 1] = heldQuest() end\nemit({{ before = before, after = after, rows = sharedRows() }})"
		),
	);
	let r = &out[0];
	assert_eq!(r["before"], json!(9600), "{r}");
	assert_eq!(r["after"], json!([false, false, false, false, false, false]), "the line is let go once nothing is shared: {r}");
	assert!(!r["rows"][0].as_str().unwrap().contains("free"), "{r}");
}

// The report of 2026-12-05 (Stranglethorn, a level 34 druid killing Lashtail Raptors, level 35 to 36): quest 568 was the
// 27th of 32 quests in the log, so the 12-row limit cut it from "Shared work", and the guide's later step for it
// was held back by the level rule without a word. The rows now read shown lines first, then the nearest place, and a
// line the level rule holds back says so. Raptors of level 8 stand in for them at level 5 here.
fn raptors() -> QuestDb {
	let data = data_with(|files| {
		files.get_mut("npcs.json").unwrap()["9801"] =
			json!({ "id": 9801, "name": "Lashtail Raptor", "level": 8, "levelMax": 8, "faction": null, "spawns": { "1429": { "f": "e", "pts": [[47.7, 35.5], [47.9, 35.6]] } } });
		files.get_mut("quests.json").unwrap()["9620"] = json!({
			"id": 9620, "title": "Raptor Defense", "level": 8, "minLevel": 1, "races": null, "classes": null,
			"start": { "npc": [197], "object": [], "item": [] }, "end": { "npc": [197], "object": [] },
			"pre": [], "excl": [], "next": null,
			"objectives": [{ "type": "kill", "id": 9801, "count": 15, "text": "Lashtail Raptor" }],
			"objectiveText": "", "zone": 1429, "xp": null, "skill": null, "event": null, "source": ["fixture"]
		});
	});
	build_db(data.path())
}

#[test]
fn the_report_keeps_the_quest_the_level_rule_holds_back_and_says_why_then_shows_it_once_a_raptor_is_dead() {
	let db = raptors();
	let guide = GUIDE.replace(
		r#"{ title = "End""#,
		r#"{ title = "Raptors", goals = { { t = "kill", target = "Lashtail Raptor", npc = 9801, count = 15, quest = 9620, oi = 1, lvl = 8, map = 1429, x = 47.7, y = 35.5 } } },
		{ title = "End""#,
	);
	let script = r#"
		HopHopQuest.Set("behavior.whileHereRadius", 60)
		stub.world.accept(7, { 10 })
		for q = 1001, 1013 do stub.world.accept(q, { 1 }) end
		stub.world.accept(9620, { { text = "Lashtail Raptor slain: 0/15", type = "monster", required = 15, fulfilled = 0 } }, "Raptor Defense")
		stub.advance(0.6)
		local function row()
			for _, l in ipairs(HopHopQuest.UI.RoutingReport.Lines()) do
				if l:find("^  quest 9620 objective") then return l end
			end
			return "no row"
		end
		emit({ row(), lines() })
		stub.world.progress(9620, 1, 1); stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)
		emit({ row(), lines() })
	"#;
	let out = emitted(&RunAddon {
		stubs: vec!["stub_world.lua", "stub_quests.lua"],
		before: format!("stub.quests.dbFiles = {}\n{WORLD}", db.lua_files()),
		addons: vec![Addon::name("HopHopQuest")],
		saved: vec![("HopHopQuest".into(), r#"HopHopQuestCharDB = { schema = 1, guide = "test/shared" }"#.into())],
		script: [TEST_PACK, TEST_SOURCE, &guide, HELPERS, "stub.login()", r#"stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)"#, script].join("\n"),
		..Default::default()
	});
	let before = out[0][0].as_str().unwrap();
	assert!(before.contains("no line: its mobs are level 8") && before.contains("none of them is dead yet"), "the row says why: {before}");
	assert!(!out[0][1].as_str().unwrap().contains("-4:962001"), "no line before a kill: {:?}", out[0]);
	let after = out[1][0].as_str().unwrap();
	// Since 0.5 one line stands for a quest a later step of the guide works: that step's line, not a second one.
	assert!(after.contains("shown") || after.contains("that step's line stands for it"), "after a kill the line is shown: {after}");
	assert!(!out[0][1].as_str().unwrap().contains("2:1"), "no line of the later step before a kill: {:?}", out[0]);
	assert!(out[1][1].as_str().unwrap().contains("2:1"), "the later step's line is a row: {:?}", out[1]);
}

// A reason the arrow log keeps is for the one entry written next. The report of 2026-12-05 read "a nearer spot of the same
// goal" on the line the arrow took in the same second as a spot change: the second entry reused the first's reason.
#[test]
fn an_arrow_log_reason_is_spent_by_the_entry_that_takes_it() {
	let out = run(
		&tusks(),
		r#"
		local AL = HopHopQuest.Nav.ArrowLog
		AL.Clear()
		AL.Because("the first reason")
		AL.OnTarget({ map = 1429, x = 10, y = 10, label = "one", kind = "kill" })
		stub.advance(0.1)
		AL.OnTarget({ map = 1429, x = 20, y = 20, label = "two", kind = "kill" })
		stub.advance(0.1)
		local why = {}
		for _, e in ipairs(AL.Entries()) do why[#why + 1] = e.why or false end
		emit(why)"#,
	);
	assert_eq!(out, vec![json!(["the first reason", false])]);
}
