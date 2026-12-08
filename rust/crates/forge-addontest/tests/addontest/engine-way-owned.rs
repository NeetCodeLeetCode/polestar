//! A line that is one of the guide's own next stops, with the step reorder on (addon/HopHopQuest/Core/StopPlanner.lua,
//! Plan.Best: the stops the reorder owns never start a path the arrow takes). The On the way list, the maps and the
//! routing report read where each line lies on the way; for such a line it said "off the route" even when its camp lay
//! right on the walk (the Thousand Needles report of 2026-12-04: Saltstone Crystalhide 145 yd away on the way to the
//! basilisks, the third stop of the guide). The arrow's own take is unchanged: the reorder owns that stop.
//!
//! Elwynn here is 3000 yd across (30 yd per map percent on x) and 2000 yd high (20 yd per percent on y).

use forge_addontest::scenario::played;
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
"#;

// Step 1 (live): the basilisks 290 yd north. Step 2: a stop at the player's place. Step 3: the crystalhides, the guide's
// point 540 yd south, a camp 155 yd north of the player (on the way to the basilisks). Step 4: a far stop.
// `camp`: the y of that camp.
fn guide(camp: &str) -> String {
	format!(
		r#"
HopHopQuest.RegisterGuide({{
	id = "test/way", pack = "test", title = "Way", minLevel = 1, maxLevel = 10,
	steps = {{
		{{ title = "Basilisks", goals = {{ {{ t = "kill", target = "Basilisk", npc = 299, count = 8, quest = 33, oi = 1, map = 1429, x = 47.6, y = 30.6,
			spots = {{ {{ x = 47.6, y = 30.6, r = 15, n = 8 }} }} }} }} }},
		{{ title = "Raceway", goals = {{ {{ t = "goto", map = 1429, x = 47.6, y = 45.1, r = 10 }} }} }},
		{{ title = "Southern flats", goals = {{ {{ t = "kill", target = "Crystalhide", npc = 6, count = 10, quest = 7, oi = 1, map = 1429, x = 47.6, y = 72.0,
			spots = {{ {{ x = 47.6, y = 72.0, r = 15, n = 5 }}, {{ x = 47.6, y = {camp}, r = 15, n = 5 }} }} }} }} }},
		{{ title = "Far", goals = {{ {{ t = "goto", map = 1429, x = 20.0, y = 80.0, r = 10 }} }} }},
	}},
}})
QUEST = {{ ["1:1"] = 33, ["3:1"] = 7 }}
"#
	)
}

const HELPERS: &str = r#"
E = HopHopQuest.Engine
w = stub.world
function flush() stub.advance(0.6) end
function rows()
	local out = {}
	E.WayCounts() -- a reader weighs first, as the list does
	for _, v in ipairs(E.GetWhileHereList(true)) do out[#out + 1] = v.step .. ":" .. v.index .. " " .. tostring(v.way) .. " " .. (v.yards and math.floor(v.yards) or "-") end
	return out
end
"#;

const ON: &str = r#"HopHopQuest.Set("behavior.stepReorder", true); HopHopQuest.Set("behavior.whileHereAim", true); HopHopQuest.Set("behavior.whileHereRadius", 250); flush(); flush()"#;
const ON_PLAIN: &str = r#"HopHopQuest.Set("behavior.stepReorder", true); HopHopQuest.Set("behavior.whileHereAim", true); HopHopQuest.Set("behavior.whileHereRadius", 250); stub.advance(1.2)"#;

fn run(camp: &str, setup: &str, script: &str) -> Vec<Value> {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: WORLD.into(),
		addons: vec![Addon::name("HopHopQuest")],
		saved: vec![("HopHopQuest".into(), r#"HopHopQuestCharDB = { schema = 1, guide = "test/way" }"#.to_string())],
		script: [TEST_PACK, TEST_SOURCE, &guide(camp), HELPERS, "stub.login()", r#"stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)"#, setup, script].join("\n"),
		..Default::default()
	})
}

// The player clicked the basilisks (a row, as in the report), then the list is read. The crystalhide camp is 155 yd north
// of the player, between them and the basilisks: the walk through it adds nothing.
#[test]
fn work_on_the_way_that_is_the_guides_own_next_stop_is_on_the_way_with_the_reorder_on() {
	let out = run("37.4", ON, "E.AimGoal(1, 1); flush(); flush(); emit(rows())");
	let rows = out[0].as_array().unwrap();
	assert!(rows.iter().any(|r| r.as_str().unwrap() == "3:1 now 155"), "the crystalhide camp is on the way: {rows:?}");
	assert!(!rows.iter().any(|r| r.as_str().unwrap().starts_with("3:1 off")), "{rows:?}");
}

// The arrow's own take is unchanged: with nothing clicked the arrow stays on the guide's goal, the reorder owns the stop.
#[test]
fn the_arrow_still_does_not_take_the_guides_own_next_stop() {
	let out = run("37.4", ON, r#"flush(); flush(); local x = E.GetWaypoint(); emit(x.stepIndex .. ":" .. x.goalIndex); emit(HopHopQuest.Course.Last("aim").why)"#);
	assert_eq!(out[0], json!("1:1"));
}

// The routing report says why, and the maps draw the line: its row and its objective say the guide's own stop and not
// a limit it did not reach, and the line's area is a pink area on both maps' layer (the minimap draws a layer with
// minimapAreas; nav.hereAreas is one).
#[test]
fn the_report_names_the_owner_and_the_line_is_drawn_on_the_maps() {
	let out = run(
		"37.4",
		ON,
		r#"E.AimGoal(1, 1); flush(); flush()
		local Pins = HopHopQuest.Pins
		local areas = 0
		for _, p in ipairs(Pins.GetLayer("nav.hereAreas") or {}) do if p.areaOnly then areas = areas + 1 end end
		emit(areas)
		local seen = {}
		for _, l in ipairs(HopHopQuest.UI.RoutingReport.Lines()) do
			if l:find("quest 7 ") or l:find("^Take nearby") or l:find("^On the way list") then seen[#seen + 1] = l end
		end
		emit(seen)"#,
	);
	assert!(out[0].as_u64().unwrap() > 0, "the camp's area is drawn: {out:?}");
	let seen: Vec<&str> = out[1].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
	assert!(seen.iter().any(|l| l.starts_with("On the way list: 1 now, 0 later, 0 off the route")), "{seen:?}");
	assert!(seen.iter().any(|l| l.contains("quest 7 (work)") && l.contains("on the way now")), "{seen:?}");
}

// The arrow free to take lines: the poll's reason for the owned line is the guide's stop (the report's words).
#[test]
fn the_arrow_says_the_guides_own_stop_not_the_limit() {
	let out = run(
		"37.4",
		ON,
		r#"flush(); flush()
		local st = E.RoutingState()
		for _, l in ipairs(st.aim.last and st.aim.last.lines or {}) do
			if l.quest == 7 then emit(HopHopQuest.UI.RoutingReport.WhyObjective(1, l, st.aim.last, st.aim)) end
		end"#,
	);
	assert_eq!(out, vec![json!(" · lost: the guide's own next stop, which the step reorder owns")]);
}

// Every second of a walk to the basilisks past the camp: the scenario rule `work-on-the-way-is-not-off` holds.
#[test]
fn a_walk_past_the_camp_breaks_no_rule() {
	let p = played(&guide("37.4"), ON_PLAIN, "events = {}", 60);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
}
