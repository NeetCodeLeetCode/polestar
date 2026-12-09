//! The XP a quest opens (addon/HopHopQuest/Core/ChainValue.lua, ns.ChainValue.Of): its own reward and its follow-ups'
//! rewards on the route, at the character's level. The chain is the Horde Barrens one from Plainstrider Menace:
//! Plainstrider Menace (12) -> The Zhevra (13) -> Prowlers of the Barrens (15) -> Echeyakee (16) -> The Angry
//! Scytheclaws (17) -> Jorn Skyseer (18) -> Ishamuhale (19), with the guides' quest ids, levels and prerequisites. At
//! level 20 the first two are grey, and "Skip grey quests" keeps them because the quests after them are worth doing.
//! The Codex is faked: its XP numbers are test numbers, not the game's. Real Core manifest, stub world.

use forge_addontest::{emitted, Addon, RunAddon, TEST_PACK, TEST_SOURCE};
use serde_json::{json, Value};

const WORLD: &str = r#"
local w = stub.world
w.addMap(1413, { name = "The Barrens", c = 1, left = 3000, right = -7133, top = 3000, bottom = -3756 })
w.moveTo(1413, 51.5, 30.4)
w.race, w.raceName, w.faction, w.class, w.className = "Tauren", "Tauren", "Horde", "DRUID", "Druid"
w.level = 20
"#;

const GUIDE: &str = r#"
local function accept(q, title, qlvl, pre) return { goals = { { t = "accept", quest = q, title = title, qlvl = qlvl, pre = pre } } } end
HopHopQuest.RegisterGuide({ id = "test/barrens", pack = "test", title = "The Barrens", faction = "Horde", minLevel = 10, maxLevel = 25, steps = {
	accept(844, "Plainstrider Menace", 12),
	accept(845, "The Zhevra", 13, { 844 }),
	accept(903, "Prowlers of the Barrens", 15, { 845 }),
	accept(881, "Echeyakee", 16, { 903 }),
	accept(905, "The Angry Scytheclaws", 17, { 881 }),
	accept(3261, "Jorn Skyseer", 18, { 905 }),
	accept(882, "Ishamuhale", 19, { 3261 }),
} })
XP = { [844] = 600, [845] = 700, [903] = 1000, [881] = 1100, [905] = 1200, [3261] = 1250, [882] = 1350 }
HopHopQuest.Codex = { IsLoaded = function() return true end, Quest = function(id) return XP[id] and { xp = XP[id] } or nil end }
"#;

fn run(setup: &str, script: &str) -> Value {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: format!("{WORLD}{setup}"),
		addons: vec![Addon::files("HopHopQuest", &["Core/Core.xml"])],
		saved: vec![("HopHopQuest".into(), "HopHopQuestDB = { schema = 1, settings = { behavior = { skipGrey = true } } }; HopHopQuestCharDB = nil".into())],
		script: format!(
			"{TEST_PACK}\n{TEST_SOURCE}\n{GUIDE}\nE = HopHopQuest.Engine\nstub.login()\nstub.fire(\"QUEST_LOG_UPDATE\"); stub.advance(0.6)\nE.SetGuide(\"test/barrens\"); stub.advance(0.25)\n{script}"
		),
		..Default::default()
	})
	.remove(0)
}

const OF: &str = r#"
local g = HopHopQuest.Guides.Get("test/barrens")
local function of(q, level) local xp, n = HopHopQuest.ChainValue.Of(q, level, g) return { xp, n } end
local first = E.GetStepView(1).goals[1]
emit({ opener = of(844, 20), mid = of(905, 20), last = of(882, 20), low = of(844, 14), kept = first.status ~= "na" })
"#;

#[test]
fn a_grey_opener_is_worth_its_whole_chain_at_the_characters_level() {
	assert_eq!(
		run("", OF),
		json!({
			// 600 x 0.5 (8 levels below) + 700 x 0.6 (7 below) + the five at full XP.
			"opener": [300 + 420 + 1000 + 1100 + 1200 + 1250 + 1350, 7],
			"mid": [1200 + 1250 + 1350, 3],
			"last": [1350, 1],
			// At 14 every quest of the chain pays in full.
			"low": [600 + 700 + 1000 + 1100 + 1200 + 1250 + 1350, 7],
			// Skip grey quests keeps the grey opener: quests worth doing need it.
			"kept": true,
		})
	);
}

#[test]
fn a_quest_already_done_adds_nothing_and_the_chain_after_it_still_counts() {
	let out = run("stub.world.complete({ 845 })", OF);
	assert_eq!(out["opener"], json!([300 + 1000 + 1100 + 1200 + 1250 + 1350, 6]), "{out}");
}
