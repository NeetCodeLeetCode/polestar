//! The numbers a suggestion must clear (addon/Polestar/Core/Bar.lua). Each feature reads its number there and keeps its
//! own name for it. The test holds every name equal to its source and to the value it had before the move, so no
//! feature judges a change by a different number than another.

use forge_addontest::{emitted, Addon, RunAddon, TEST_PACK};
use serde_json::json;

#[test]
fn every_feature_reads_the_one_bar_and_the_values_are_the_old_ones() {
	let out = emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		addons: vec![Addon::name("Polestar")],
		login: true,
		script: format!(
			r#"{TEST_PACK}
stub.advance(0.5)
local P, B = Polestar, Polestar.Bar
local aim = P.Engine.RoutingState().aim
emit({{
	bar = {{ B.FREE_SECS, B.LEAVE, B.NEAR_PLACE_SECS, B.NEAR_GUIDE_SECS }},
	free = {{ aim.free == B.FREE_SECS, P.Detour.MIN_SECS == B.FREE_SECS }},
	leave = {{ P.NextStop.LEAVE_MARGIN == B.LEAVE, P.OnTheWay.GROW == B.LEAVE }},
	near = {{ P.NextStop.NEAR_SECS == B.NEAR_PLACE_SECS, P.UI.NextStopCard.NEAR_SECS == B.NEAR_GUIDE_SECS }},
}})"#
		),
		..Default::default()
	})
	.remove(0);
	assert_eq!(
		out,
		json!({
			"bar": [3, 1.5, 180, 300],
			"free": [true, true],
			"leave": [true, true],
			"near": [true, true],
		})
	);
}

// The bench changes the aim planner's bar with Engine.AimBar (tools/bench.js whatif --lua); nothing in the addon calls it.
#[test]
fn the_bench_can_change_the_aim_bar_and_read_it_back() {
	let out = emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		addons: vec![Addon::name("Polestar")],
		login: true,
		script: format!(
			r#"{TEST_PACK}
stub.advance(0.5)
local E = Polestar.Engine
local t0, r0 = E.AimBar()
local t1, r1 = E.AimBar(1.5)
local t2, r2 = E.AimBar(2, 1)
local aim = E.RoutingState().aim
E.AimBar(t0, r0)
emit({{ start = {{ t0, r0 }}, half = {{ t1, r1 }}, own = {{ t2, r2 }}, read = {{ aim.trigger, aim.release }}, back = {{ E.AimBar() }} }})"#
		),
		..Default::default()
	})
	.remove(0);
	assert_eq!(out, json!({ "start": [3, 1.5], "half": [1.5, 0.75], "own": [2, 1], "read": [2, 1], "back": [3, 1.5] }));
}
