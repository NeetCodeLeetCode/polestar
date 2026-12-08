//! The way the arrow takes on a flight step (fork switch fork.travelShown, Own.flyShown in
//! addon/HopHopQuest/Core/Engine.lua). With the travel planner on, a flight step's arrow leads to the flight's end and
//! the route picks the way there. The Barrens report (Tauren Druid, level 22, guide step 71): the step read "Go to
//! Ratchet flight master, then fly to Crossroads", while the arrow walked straight to the Crossroads. Now the goto
//! reads as skipped with why when the route does not fly from that flight master, and the flight's line says when
//! the route walks. Nav is faked: its taxi nodes, the known ones and the route's legs.

use forge_addontest::{emitted, Addon, RunAddon, TEST_PACK, TEST_SOURCE};
use serde_json::{json, Value};

const WORLD: &str = r#"
local w = stub.world
w.addMap(1413, { name = "The Barrens", c = 1, left = 3000, right = -7133, top = 3000, bottom = -3756 })
w.moveTo(1413, 49.5, 44.3)
"#;

// The nodes on the stub world's own map frames (no `f`), as the guide's goals are.
const NAV: &str = r#"
NODES = {
	[25] = { id = 25, name = "Crossroads, The Barrens", c = 1, map = 1413, x = 51.5, y = 30.4 },
	[80] = { id = 80, name = "Ratchet, The Barrens", c = 1, map = 1413, x = 63.1, y = 37.1 },
	[77] = { id = 77, name = "Camp Taurajo, The Barrens", c = 1, map = 1413, x = 44.4, y = 59.1 },
}
KNOWN = { [25] = true, [80] = true, [77] = true }
ROUTE = nil
HopHopQuest.Nav = {
	GetTaxiNode = function(id) return id and NODES[id] end,
	GetKnownTaxiNodes = function() return KNOWN end,
	EstimateTravel = function() return nil end,
	HandedOff = function() return false end,
	UsingTomTomArrow = function() return false end,
	GetRoute = function() return ROUTE, ROUTE and 1 or nil end,
}
HopHopQuest.Set("nav.travel", true)
stub.fire("QUEST_LOG_UPDATE")
"#;

// The Barrens guide's step 71, as the Tauren Druid saw it, and the Crossroads stop after it.
const GUIDE: &str = r#"
HopHopQuest.RegisterGuide({ id = "test/barrens", pack = "test", title = "The Barrens", minLevel = 1, maxLevel = 60, steps = {
	{ title = "Fly to Crossroads", goals = {
		{ t = "goto", map = 1413, x = 63.1, y = 37.1, text = "Ratchet flight master" },
		{ t = "fly", location = "Crossroads", node = 25 },
	} },
	{ title = "The Crossroads", goals = { { t = "turnin", quest = 3281, title = "Stolen Silver", npc = 3464, map = 1413, x = 52.2, y = 31.9 } } },
} })
"#;

// The step's two lines (status and notice) with `setup` run first.
fn lines(setup: &str) -> Value {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: WORLD.to_string(),
		addons: vec![Addon::files("HopHopQuest", &["Core/Core.xml"])],
		script: format!(
			r#"{TEST_PACK}
{TEST_SOURCE}
{GUIDE}
E = HopHopQuest.Engine
stub.login()
{NAV}
{setup}
E.SetGuide("test/barrens"); stub.advance(0.25)
local wp, v = E.GetWaypoint(), E.GetStepView(1)
local function line(g) return {{ g.status, g.noticeText or false }} end
emit({{ arrow = {{ wp and wp.goalIndex or false, wp and wp.kind or false }}, goto = line(v.goals[1]), fly = line(v.goals[2]) }})"#
		),
		..Default::default()
	})
	.remove(0)
}

// A route that flies from flight master `from` (a node of NODES) to the Crossroads, after a walk there.
fn flies_from(from: u32) -> String {
	format!(r#"ROUTE = {{ {{ kind = "walk", label = "Walk" }}, {{ kind = "fly", label = "Fly to Crossroads", stops = {{ NODES[{from}], NODES[25] }} }} }}"#)
}

#[test]
fn a_walk_to_a_flight_master_the_route_does_not_take_reads_as_not_needed_with_why() {
	// The report's case: no flight in the route, the arrow walks straight to the Crossroads.
	assert_eq!(
		lines(""),
		json!({
			"arrow": [2, "fly"],
			"goto": ["skipped", "Not needed: from here, walking to Crossroads is faster than this flight."],
			"fly": ["active", "The arrow walks there: from here that is faster than this flight."],
		})
	);
	// The route flies from another flight master: the walk to Ratchet's is not needed either.
	assert_eq!(
		lines(&flies_from(77)),
		json!({
			"arrow": [2, "fly"],
			"goto": ["skipped", "Not needed: the arrow flies from Camp Taurajo instead."],
			"fly": ["active", false],
		})
	);
}

#[test]
fn the_step_reads_as_written_when_the_route_flies_from_the_named_flight_master_or_the_switch_is_off() {
	let written = json!({ "arrow": [2, "fly"], "goto": ["active", false], "fly": ["active", false] });
	assert_eq!(lines(&flies_from(80)), written, "the route flies from Ratchet, as the guide says");
	assert_eq!(lines(r#"HopHopQuest.Set("fork.travelShown", false)"#), written, "My features > Show the way the arrow takes on a flight step, off");
}

#[test]
fn a_landing_not_learned_yet_says_so_instead_of_faster() {
	// The Crossroads flight point not learned: the planner never flies to it, so the route walks, and the lines say
	// why: not that walking is faster.
	assert_eq!(
		lines("KNOWN[25] = nil"),
		json!({
			"arrow": [2, "fly"],
			"goto": ["skipped", "Not needed: you have not learned the flight point at Crossroads yet, so the arrow walks there."],
			"fly": ["active", "The arrow walks there: you have not learned this flight point yet."],
		})
	);
}
