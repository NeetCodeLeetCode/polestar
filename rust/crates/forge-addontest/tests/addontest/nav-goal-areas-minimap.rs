//! The step's other goals' map areas on the minimap (addon/HopHopQuest/Nav/Layers.lua updateAreas, switch
//! fork.minimapGoalAreas). The Thousand Needles report of 2026-12-04: the player stood inside a faint area of the step's
//! other goals, drawn on the world map, and the minimap showed nothing. With the switch on (the default) the minimap
//! shades those regions too, and only the regions: marks of exact places stay on the world map. Off: as before.
//!
//! Elwynn here is 3000 yd across (30 yd per map percent on x) and 2000 yd high (20 yd per percent on y).

use forge_addontest::{emitted, Addon, RunAddon, TEST_PACK, TEST_SOURCE};
use serde_json::{json, Value};

const WORLD: &str = r#"
local w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.level = 5
w.zone, w.subzone = "Elwynn Forest", ""
w.moveTo(1429, 47.6, 45.1)
w.onQuest(33, { { required = 8, fulfilled = 0 } }, "Basilisks")
w.onQuest(7, { { required = 10, fulfilled = 0 } }, "Crystalhides")
w.onQuest(60, { { required = 5, fulfilled = 0 } }, "Rubble")
"#;

// One step, three goals: the basilisks 290 yd north (the arrow's goal), crystalhides in two camps round the player
// (a region the player stands in), and rubble at four exact places near the player.
const GUIDE: &str = r#"
HopHopQuest.RegisterGuide({
	id = "test/mini", pack = "test", title = "Mini", minLevel = 1, maxLevel = 10,
	steps = {
		{ title = "Flats", goals = {
			{ t = "kill", target = "Basilisk", npc = 299, count = 8, quest = 33, oi = 1, map = 1429, x = 47.6, y = 30.6, spots = { { x = 47.6, y = 30.6, r = 15, n = 8 } } },
			{ t = "kill", target = "Crystalhide", npc = 6, count = 10, quest = 7, oi = 1, map = 1429, x = 47.6, y = 45.1,
				spots = { { x = 47.6, y = 45.1, r = 30, n = 5 }, { x = 47.6, y = 46.1, r = 30, n = 5 } } },
			{ t = "collect", item = 5798, itemName = "Rocket Car Parts", count = 5, quest = 60, oi = 1, npc = 476, map = 1429, x = 47.6, y = 44.1,
				spots = { { x = 47.6, y = 44.1, r = 0, n = 1 }, { x = 47.0, y = 45.1, r = 0, n = 1 } } },
		} },
	},
})
"#;

const HELPERS: &str = r#"
E, Pins = HopHopQuest.Engine, HopHopQuest.Pins
function flush() stub.advance(0.6) end
"#;

fn run(script: &str) -> Vec<Value> {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: WORLD.into(),
		addons: vec![Addon::name("HopHopQuest")],
		saved: vec![("HopHopQuest".into(), r#"HopHopQuestCharDB = { schema = 1, guide = "test/mini" }"#.to_string())],
		script: [TEST_PACK, TEST_SOURCE, GUIDE, HELPERS, "stub.login()", r#"stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)"#, script].join("\n"),
		..Default::default()
	})
}

// What the minimap draws of the other goals' layer: shaded regions and marks.
const LOOK: &str = r#"
function look()
	local marks = 0
	for _, p in ipairs(Pins.GetLayer("nav.goalAreas") or {}) do if not p.areaOnly then marks = marks + 1 end end
	return { hulls = #Pins.GetMinimapHulls("nav.goalAreas"), frames = #Pins.GetMinimapFrames("nav.goalAreas"), marks = marks }
end
"#;

#[test]
fn the_step_s_other_goals_shade_the_minimap_with_the_switch_on_and_not_with_it_off() {
	let out = run(&format!(
		r#"{LOOK}
		E.AimGoal(1, 1); flush(); flush()
		emit(look())
		HopHopQuest.Set("fork.minimapGoalAreas", false); flush()
		emit(look())
		HopHopQuest.Set("fork.minimapGoalAreas", true); flush()
		emit(look())"#
	));
	assert!(out[0]["hulls"].as_u64().unwrap() > 0, "the region the player stands in shades the minimap: {out:?}");
	assert_eq!(out[1]["hulls"], 0, "the switch off: no shading on the minimap: {out:?}");
	assert_eq!(out[2]["hulls"], out[0]["hulls"], "the switch on again: {out:?}");
}

#[test]
fn the_marks_of_exact_places_stay_on_the_world_map() {
	let out = run(&format!(
		r#"{LOOK}
		E.AimGoal(1, 1); flush(); flush()
		emit(look())"#
	));
	assert_eq!(out[0]["frames"], json!(0), "no mark of the other goals on the minimap: {out:?}");
}
