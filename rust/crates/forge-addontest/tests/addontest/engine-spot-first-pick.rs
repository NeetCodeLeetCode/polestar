//! The Gorilla Fang report (zip 43, Stranglethorn): the player killed Chucky among the gorilla camps of Mistvale, the guide
//! moved on to the fangs, and the arrow led 1,000 yd north to a spot beside the Skullsplitter ruins, 23 s later back to a camp
//! 190 yd away. Ground fought on within the last five minutes counts as visited (Spots.repick), so every camp around the
//! player was left out of the first pick, and the nearest spot that was not left out was the far one. A first pick now walks
//! past worked ground only to a fresh spot within Spots.RELEASE yards (the reach a camp left on its own hops to,
//! Spots.hopsTo); else the nearest worked ground within it comes first, and the dwell moves the arrow on if nothing is there.
//! Real Core manifest, stub world: Stranglethorn here is 63 yd per map percent across (x), 42 down (y).

use forge_addontest::{emitted, Addon, RunAddon, TEST_PACK, TEST_SOURCE};
use serde_json::Value;

const WORLD: &str = r#"
local w = stub.world
w.addMap(1434, { name = "Stranglethorn Vale", c = 0, left = 3200, right = -3200, top = 2135, bottom = -2135 })
w.race, w.faction, w.class, w.className, w.level = "Tauren", "Horde", "DRUID", "Druid", 47
w.onQuest(609, { 1 }, "Chucky")
"#;

// Step 1: Chucky, killed at two camps (the guide's Pirate ghosts step). Step 2: the fangs of the Unbagwa step, from
// gorillas at three camps beside Chucky and one far to the north (`extra`: more spots).
fn guide(extra: &str) -> String {
	format!(
		r#"
HopHopQuest.RegisterGuide({{ id = "test/gorillas", pack = "test", title = "gorillas", faction = "Horde", minLevel = 40, maxLevel = 50, zone = 1434, steps = {{
	{{ title = "Chucky", goals = {{ {{ t = "kill", target = "Chucky", npc = 1, count = 1, quest = 609, oi = 1, map = 1434, x = 40, y = 58.2,
		spots = {{ {{ x = 40, y = 58.2, r = 15, n = 2 }}, {{ x = 38, y = 60.5, r = 15, n = 2 }} }} }} }} }},
	{{ title = "Unbagwa", goals = {{
		{{ t = "collect", item = 2799, itemName = "Gorilla Fang", count = 10, map = 1434, x = 33.7, y = 63.3,
			spots = {{ {{ x = 33.7, y = 63.3, r = 40, n = 3 }}, {{ x = 37.8, y = 61.3, r = 40, n = 3 }}, {{ x = 47.9, y = 37.6, r = 40, n = 3 }}{extra} }} }},
	}} }},
	{{ goals = {{ {{ t = "level", level = 60 }} }} }},
}} }})
"#
	)
}

fn run(extra: &str, script: &str) -> Vec<Value> {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: WORLD.into(),
		addons: vec![Addon::files("HopHopQuest", &["Core/Core.xml"])],
		saved: vec![("HopHopQuest".into(), r#"HopHopQuestCharDB = { schema = 1, guide = "test/gorillas" }"#.into())],
		script: format!(
			r#"{TEST_PACK}
{TEST_SOURCE}
{}
E = HopHopQuest.Engine; w = stub.world
function arrow() local wp = E.GetWaypoint(); return wp and wp.x and (wp.x .. "," .. wp.y) or "none" end
stub.login()
HopHopQuest.Set("behavior.autoAccept", false)
HopHopQuest.Set("behavior.autoTurnin", false)
stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)
-- Fights at the two camps beside the stop and at Chucky's (10 s each), then Chucky dies: the guide moves on.
stub.inCombat = true
for _, p in ipairs({{ {{ 33.7, 63.3 }}, {{ 37.8, 61.3 }}, {{ 40, 58 }} }}) do
	w.moveTo(1434, p[1], p[2])
	for _ = 1, 20 do stub.advance(0.5) end
end
stub.inCombat = false
w.progress(609, 1, 1); w.finish(609)
stub.advance(0.6); stub.advance(0.6)
{script}"#,
			guide(extra)
		),
		..Default::default()
	})
}

// The first pick after the fights: the camp 190 yd away, not the fresh spot 1,000 yd north (47.9,37.6).
#[test]
fn a_first_pick_beside_worked_ground_does_not_send_the_arrow_a_thousand_yards() {
	let out = run("", "emit(arrow()); emit(E.GetLiveStep())");
	assert_eq!(out[1], 2, "the guide is on the fangs");
	assert_eq!(out[0], "37.8,61.3", "the nearest camp, worked on a minute ago, is the pick: 190 yd, not 1,000");
}

// A fresh spot within the reach of a camp left on its own still wins over worked ground: 190 yd from the player.
#[test]
fn a_fresh_spot_within_four_hundred_yards_still_beats_worked_ground() {
	let out = run(r#", { x = 43, y = 55, r = 40, n = 3 }"#, "emit(arrow())");
	assert_eq!(out[0], "43,55");
}
