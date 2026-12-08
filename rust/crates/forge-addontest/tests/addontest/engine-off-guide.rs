//! Quests the player took by hand that no guide of the route plans (addon/HopHopQuest/Core/OffGuide.lua). The report of
//! 2026-12-05 (Desolace, Autopilot on): the arrow took "Collect Bloodbelly Fish" for quest 5386, which no guide takes,
//! and let it go a few minutes later. With Autopilot on in a level-range guide the work of such a quest gets no line, so
//! the arrow, Take nearby objectives and the On the way list leave it alone. A quest a later guide of the route hands in,
//! one HopHopQuest offered itself, and every quest with Autopilot off stay as they were. Real Core manifest, stub world, a
//! quest database built from the fixture plus three quests.

use forge_addontest::questdb::{build_db, data_with, QuestDb};
use forge_addontest::{emitted, Addon, RunAddon, TEST_PACK, TEST_SOURCE};
use serde_json::{json, Value};

const WORLD: &str = r#"
local w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.level = 5
w.zone, w.subzone = "Elwynn Forest", ""
w.moveTo(1429, 47.6, 35.1)
w.titles[7] = "Kobold Camp Cleanup"
w.titles[9600] = "Tusks"
w.titles[9620] = "Whiskers"
w.titles[9630] = "Hides"
w.titles[9640] = "Fur"
w.titles[9650] = "Pelts"
w.titles[9660] = "Class"
"#;

// Step 1 (live): kill the vermin for quest 7. Quest 9600 (tusks) is in the log and no guide takes it. The next guide hands
// in 9620 (whiskers). 9630 (hides) is in the log, no guide takes it, and HopHopQuest offered it itself in one test.
const GUIDES: &str = r#"
HopHopQuest.RegisterGuide({
	id = "test/off", pack = "test", title = "Off", minLevel = 1, maxLevel = 10, next = "test/later",
	steps = {
		{ title = "Kobolds", goals = { { t = "kill", target = "Kobold Vermin", npc = 6, count = 10, quest = 7, oi = 1, map = 1429, x = 47.6, y = 35.1 } } },
		{ title = "End", goals = { { t = "level", level = 6 } } },
	},
})
HopHopQuest.RegisterGuide({
	id = "test/later", pack = "test", title = "Later", minLevel = 5, maxLevel = 12,
	steps = {
		{ title = "Hand in", goals = { { t = "turnin", quest = 9620, title = "Whiskers", npc = 998, npcName = "Someone", map = 1429, x = 70, y = 70 } } },
		-- Pelts (9650) is handed in only by a character who carries quest 9999: the route does not do this step for one who does not.
		{ title = "Pelts", when = { { k = "onquest", q = { 9999 } } }, goals = { { t = "turnin", quest = 9650, title = "Pelts", npc = 998, npcName = "Someone", map = 1429, x = 70, y = 70 } } },
	},
})
-- A guide that is no level-range guide: a class guide with its own quest 9660 (a step that works it).
HopHopQuest.RegisterGuide({
	id = "test/class", pack = "test", title = "Class", category = "Class", minLevel = 1, maxLevel = 60,
	steps = {
		{ title = "Class work", goals = { { t = "task", text = "Hand in the class quest" }, { t = "turnin", quest = 9660, title = "Class", npc = 998, npcName = "Someone", map = 1429, x = 70, y = 70 } } },
	},
})
"#;

const HELPERS: &str = r#"
E = HopHopQuest.Engine
function flush() stub.advance(0.25) end
-- The quests of every line the On the way list holds, hidden rows too, by quest.
function quests()
	local out = {}
	for _, v in ipairs(E.GetWhileHereList(true)) do
		if v.step == -4 then out[#out + 1] = v.quest end
	end
	table.sort(out)
	return out
end
function heldQuest() local h = E.HeldLine(); return h and h.quest or false end
function ignores()
	for _, l in ipairs(HopHopQuest.UI.RoutingReport.Lines()) do
		if l:find("^Autopilot ignores") then return l end
	end
	return false
end
"#;

fn db() -> QuestDb {
	let data = data_with(|files| {
		// A boar camp beside the player (47.6,35.1), no part of the live step's kills (the vermin, npc 6).
		files.get_mut("npcs.json").unwrap()["9702"] = json!({ "id": 9702, "name": "Near Boar", "level": 5, "faction": null, "spawns": { "1429": { "f": "e", "pts": [[48.2, 35.4], [48.0, 35.0]] } } });
		files.get_mut("items.json").unwrap()["9601"] = json!({ "id": 9601, "name": "Lion Tusk", "drops": { "npc": { "9702": 55 }, "object": {} }, "vendors": [] });
		files.get_mut("items.json").unwrap()["9621"] = json!({ "id": 9621, "name": "Boar Whisker", "drops": { "npc": { "9702": 55 }, "object": {} }, "vendors": [] });
		files.get_mut("items.json").unwrap()["9631"] = json!({ "id": 9631, "name": "Boar Hide", "drops": { "npc": { "9702": 55 }, "object": {} }, "vendors": [] });
		// Vermin fur drops from the vermin the live step kills: its work is free beside the step's own.
		files.get_mut("items.json").unwrap()["9641"] = json!({ "id": 9641, "name": "Vermin Fur", "drops": { "npc": { "6": 55 }, "object": {} }, "vendors": [] });
		for (q, item, title) in [(9600, 9601, "Tusks"), (9620, 9621, "Whiskers"), (9630, 9631, "Hides"), (9640, 9641, "Fur"), (9650, 9641, "Pelts"), (9660, 9641, "Class")] {
			files.get_mut("quests.json").unwrap()[q.to_string()] = json!({
				"id": q, "title": title, "level": 5, "minLevel": 1, "races": null, "classes": null,
				"start": { "npc": [197], "object": [], "item": [] }, "end": { "npc": [197], "object": [] },
				"pre": [], "excl": [], "next": null,
				"objectives": [{ "type": "item", "id": item, "count": 5, "text": "Item" }],
				"objectiveText": "", "zone": 1429, "xp": null, "skill": null, "event": null, "source": ["fixture"]
			});
		}
	});
	build_db(data.path())
}

fn run(db: &QuestDb, script: &str) -> Vec<Value> {
	run_in(db, "test/off", script)
}

fn run_in(db: &QuestDb, guide: &str, script: &str) -> Vec<Value> {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua", "stub_quests.lua"],
		before: format!("stub.quests.dbFiles = {}\n{WORLD}", db.lua_files()),
		addons: vec![Addon::name("HopHopQuest")],
		saved: vec![("HopHopQuest".into(), format!(r#"HopHopQuestCharDB = {{ schema = 1, guide = "{guide}" }}"#))],
		script: [TEST_PACK, TEST_SOURCE, GUIDES, HELPERS, "stub.login()", r#"stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)"#, script].join("\n"),
		..Default::default()
	})
}

const SETUP: &str = r#"
HopHopQuest.Set("behavior.whileHereRadius", 60)
stub.world.accept(7, { 10 })
for q, item in pairs({ [9600] = "Lion Tusk", [9620] = "Boar Whisker", [9630] = "Boar Hide", [9640] = "Vermin Fur" }) do
	stub.world.accept(q, { { text = item .. ": 0/5", type = "item", required = 5, fulfilled = 0 } })
end
GetQuestLogRewardXP = function() return 3 end
stub.advance(0.6)
"#;

#[test]
fn with_autopilot_off_every_quest_in_the_log_has_its_line() {
	// Each poll checks the walk to one new line (Own.hereRouteDue), so the three lines show within two seconds.
	let out = run(&db(), &format!("{SETUP}\nstub.advance(1.5)\nemit({{ quests = quests(), ignores = ignores() }})"));
	// The list keeps its first three lines with Autopilot off (HERE_SHOW): the unplanned quests 9600 and 9630 are among them.
	assert_eq!(out[0]["quests"], json!([9600, 9620, 9630]), "{}", out[0]);
	assert_eq!(out[0]["ignores"], json!(false), "the report line is there with Autopilot on only: {}", out[0]);
}

#[test]
fn with_autopilot_on_a_quest_no_guide_plans_gets_no_line_unless_the_goals_own_kills_do_all_its_work() {
	let out = run(
		&db(),
		&format!("{SETUP}\nHopHopQuest.Set(\"behavior.fastestXp\", true)\nHopHopQuest.Set(\"behavior.whileHereAim\", true)\nstub.advance(3)\nemit({{ quests = quests(), held = heldQuest(), ignores = ignores() }})"),
	);
	let r = &out[0];
	// 9620 is handed in by the next guide of the route: planned. 9600, 9630 and 9640 are on no guide, but the vermin the live
	// step kills drop 9640's fur: its work is free beside the step's own, so that line stays.
	assert_eq!(r["quests"], json!([9620, 9640]), "{r}");
	assert_ne!(r["held"], json!(9600), "{r}");
	assert_ne!(r["held"], json!(9630), "{r}");
	assert_eq!(r["ignores"], json!("Autopilot ignores: 9600, 9630, 9640 · no guide of the route takes them (quests you took by hand)"), "{r}");
}

#[test]
fn a_quest_hophopquest_offered_and_auto_accept_took_keeps_its_line_with_autopilot_on() {
	let out = run(
		&db(),
		&format!("{SETUP}\nHopHopQuest.Set(\"behavior.fastestXp\", true)\nHopHopQuest.AcceptAllow.Took(9630, \"trip\")\nstub.fire(\"QUEST_LOG_UPDATE\"); stub.advance(3)\nemit({{ quests = quests(), ignores = ignores() }})"),
	);
	let r = &out[0];
	assert_eq!(r["quests"], json!([9620, 9630, 9640]), "{r}");
	assert_eq!(r["ignores"], json!("Autopilot ignores: 9600, 9640 · no guide of the route takes them (quests you took by hand)"), "{r}");
}

#[test]
fn a_guide_feed_is_no_offer_of_hophopquest_so_its_quest_is_not_kept_by_that() {
	let out = run(&db(), &format!("{SETUP}\nHopHopQuest.AcceptAllow.Took(9600, \"guide\")\nemit(HopHopQuest.AcceptAllow.Offered(9600) or false)"));
	assert_eq!(out[0], json!(false), "{}", out[0]);
}

// The player's choice, "Include quests I picked up by hand" (behavior.handPicked, Autopilot's rows and Quick settings): on, the
// work of every quest in the log has its line as before, through the same one rule; the report says why nothing is ignored.
#[test]
fn including_quests_picked_up_by_hand_brings_every_line_back_with_autopilot_on() {
	let out = run(
		&db(),
		&format!("{SETUP}\nHopHopQuest.Set(\"behavior.fastestXp\", true)\nHopHopQuest.Set(\"behavior.handPicked\", true)\nstub.advance(3)\nemit({{ quests = quests(), ignores = ignores() }})"),
	);
	let r = &out[0];
	assert_eq!(r["quests"], json!([9600, 9620, 9630, 9640]), "{r}");
	assert_eq!(r["ignores"], json!("Autopilot ignores: none · you chose to include quests you picked up by hand (behavior.handPicked)"), "{r}");
}

#[test]
fn the_choice_is_off_by_default_and_shows_in_autopilots_rows_and_quick_settings() {
	let out = run(
		&db(),
		r#"local ok, rows = pcall(function() return HopHopQuest.UI.QuickSettings.ROWS end)
		local keys = {}
		for _, r in ipairs(ok and rows or {}) do keys[#keys + 1] = r.key or r.id end
		emit({ default = HopHopQuest.Get("behavior.handPicked"), keys = keys, fork = HopHopQuest.Fork.On("handPicked") })"#,
	);
	let r = &out[0];
	assert_eq!(r["default"], json!(false), "{r}");
	assert_eq!(r["fork"], json!(false), "{r}");
	assert_eq!(r["keys"].as_array().unwrap()[..3], [json!("behavior.fastestXp"), json!("behavior.handPicked"), json!("recalibrate")], "{r}");
}

// The route is what the character goes back to, not only the open guide: with a class guide (or a lookup, profession or
// dungeon guide) open, the guide for the level and its later guides are the route. The report of 2026-12-05 (the lookup guide
// for Gnomeregan open, quest 535 taken by hand at Tarren Mill) still showed the quest as On the way: the rule was off there.
#[test]
fn with_a_guide_that_is_no_level_range_guide_open_the_route_is_the_guide_for_the_level() {
	let out = run_in(
		&db(),
		"test/class",
		&format!("{SETUP}\nHopHopQuest.Set(\"behavior.fastestXp\", true)\nstub.advance(3)\nemit({{ leveling = E.IsLeveling(), home = HopHopQuest.RoutePlan.Home() and HopHopQuest.RoutePlan.Home().id, quests = quests(), ignores = ignores(), planned = {{ HopHopQuest.RoutePlan.Planned(9620), HopHopQuest.RoutePlan.Planned(9600), HopHopQuest.RoutePlan.Planned(7) }} }})"),
	);
	let r = &out[0];
	assert_eq!(r["leveling"], json!(false), "{r}");
	assert_eq!(r["home"], json!("test/off"), "{r}");
	// 9620 is handed in by the guide after the guide for the level, 7 is that guide's own quest: planned. 9600 is on no guide.
	assert_eq!(r["planned"], json!([true, false, true]), "{r}");
	assert!(r["ignores"].as_str().unwrap().starts_with("Autopilot ignores: 9600, "), "{r}");
	assert!(!r["quests"].as_array().unwrap().contains(&json!(9600)), "{r}");
	assert!(r["quests"].as_array().unwrap().contains(&json!(9620)), "{r}");
}

#[test]
fn with_autopilot_off_a_class_guide_leaves_every_line() {
	let out = run_in(&db(), "test/class", &format!("{SETUP}\nemit({{ quests = quests(), ignores = ignores() }})"));
	assert!(out[0]["quests"].as_array().unwrap().contains(&json!(9600)), "{}", out[0]);
	assert_eq!(out[0]["ignores"], json!(false), "{}", out[0]);
}

// A later guide's hand-in in a step the character cannot do now (`when onquest 9999` without 9999 in the log) plans nothing:
// the quest is ignored like any on no guide. With 9999 in the log the step holds and the quest is planned.
#[test]
fn a_step_that_cannot_hold_now_plans_nothing_and_one_that_holds_plans_its_quest() {
	let without = run(&db(), &format!("{SETUP}\nstub.world.accept(9650, {{ {{ text = \"Vermin Fur: 0/5\", type = \"item\", required = 5, fulfilled = 0 }} }})\nHopHopQuest.Set(\"behavior.fastestXp\", true)\nstub.advance(3)\nemit({{ planned = HopHopQuest.RoutePlan.Planned(9650), ignores = ignores() }})"));
	assert_eq!(without[0]["planned"], json!(false), "{}", without[0]);
	assert!(without[0]["ignores"].as_str().unwrap().contains("9650"), "{}", without[0]);
	let with = run(&db(), &format!("{SETUP}\nstub.world.accept(9999, {{}})\nstub.world.accept(9650, {{ {{ text = \"Vermin Fur: 0/5\", type = \"item\", required = 5, fulfilled = 0 }} }})\nHopHopQuest.Set(\"behavior.fastestXp\", true)\nstub.advance(3)\nemit({{ planned = HopHopQuest.RoutePlan.Planned(9650), ignores = ignores() }})"));
	assert_eq!(with[0]["planned"], json!(true), "{}", with[0]);
	assert!(!with[0]["ignores"].as_str().unwrap().contains("9650"), "{}", with[0]);
}
