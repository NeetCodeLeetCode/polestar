//! The return-visit service (addon/Polestar/Core/ReturnVisit.lua): the guide leaves an area and comes back to
//! it later; the service finds that return and prices doing its work now against the trip back. It is pure, so
//! the first tests give it a guide of points and a plain walking estimate (7 yd/s); the last tests run it in the
//! Engine (Own.returnTick, behavior.returnMeasure) with the route planner's own prices.

use forge_addontest::{emitted, Addon, RunAddon, TEST_PACK, TEST_SOURCE};
use serde_json::{json, Value};

// The Engine runs below use engine-course.rs's world and helpers.
use crate::engine_course::{guide, kill, run};

fn pure(script: &str) -> Vec<Value> {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		addons: vec![Addon::files("Polestar", &["Core/Core.xml"])],
		script: [TEST_PACK, TEST_SOURCE, "stub.login()", script].join("\n"),
		..Default::default()
	})
}

// A guide of one-point steps on a line: HERE is at 0, and ctx reads `P[i]` (nil: the step is not on the route)
// and `OK[i]` (false: its work cannot be done now). seconds() walks the line at 7 yd/s.
const KIT: &str = r#"
local RV = Polestar.ReturnVisit
P, OK = {}, {}
local ctx = {
	applies = function(i) return P[i] ~= nil end,
	entry = function(i) return 0, P[i], 0 end,
	exit = function(i) return 0, P[i], 0 end,
	doable = function(i) return OK[i] ~= false end,
}
function find(live) ctx.n = #P; return RV.Find(ctx, { c = 0, wx = 0, wy = 0 }, live) end
function walk(a, b) return math.abs(a.wx - b.wx) / 7 end
function lay(list) P = list end
"#;

#[test]
fn a_guide_that_leaves_and_comes_back_gives_the_run_it_comes_back_for() {
	// Step 1 here, step 2 far east, steps 3 and 4 back here, step 5 on to the far east again.
	let out = pure(&format!(
		r#"{KIT}
		lay({{ 0, 3000, 100, 200, 3000 }})
		local cand = find(1)
		emit({{ cand.steps, cand.leaveStep, cand.first.wx, cand.last.wx, cand.after.wx, cand.away.wx }})"#
	));
	assert_eq!(out, vec![json!([[3, 4], 2, 100, 200, 3000, 3000])]);
}

#[test]
fn a_guide_that_never_comes_back_gives_nothing() {
	let out = pure(&format!(r#"{KIT} lay({{ 0, 3000, 3200, 3400 }}) emit({{ find(1) == nil }})"#));
	assert_eq!(out, vec![json!([true])]);
}

#[test]
fn a_run_the_player_cannot_do_from_here_now_gives_nothing() {
	let out = pure(&format!(
		r#"{KIT}
		lay({{ 0, 3000, 100, 200, 3000 }})
		OK[4] = false
		emit({{ find(1) == nil }})"#
	));
	assert_eq!(out, vec![json!([true])]);
}

#[test]
fn the_trip_back_costs_the_walk_there_and_back_less_the_way_the_guide_takes_anyway() {
	// Away at 3000, the run at 100 to 200, then on at 3000: the trip back is 2900 + 2800 - 0 = 5700 yd (814 s).
	// Done now, the player walks 100 to the run and 2800 on, against 3000 straight: -100 yd (-14 s, the run lies
	// on the way out). The saving is the difference, 828 s.
	let out = pure(&format!(
		r#"{KIT}
		lay({{ 0, 3000, 100, 200, 3000 }})
		local cand = find(1)
		local saving, later, now = RV.Saving(cand, walk)
		emit({{ math.floor(saving), math.floor(later), math.floor(now) }})"#
	));
	let saving = out[0][0].as_i64().unwrap();
	assert!(saving > 800 && saving < 830, "saving {saving} s");
}

#[test]
fn a_return_that_costs_next_to_nothing_saves_next_to_nothing() {
	// The guide goes away 600 yd and comes back: the trip back is 900 yd (129 s), the work now costs -100 yd on
	// the way out (-14 s). The saving is 143 s: a short trip back saves little.
	let out = pure(&format!(
		r#"{KIT}
		lay({{ 0, 600, 100, 200, 600 }})
		local cand = find(1)
		local saving = RV.Saving(cand, walk)
		emit({{ math.floor(saving) }})"#
	));
	let saving = out[0][0].as_i64().unwrap();
	assert!(saving > 135 && saving < 150, "saving {saving} s");
}

#[test]
fn a_candidate_the_planner_cannot_price_has_no_saving() {
	let out = pure(&format!(
		r#"{KIT}
		lay({{ 0, 3000, 100, 200, 3000 }})
		local cand = find(1)
		emit({{ RV.Saving(cand, function() return nil end) == nil }})"#
	));
	assert_eq!(out, vec![json!([true])]);
}

// The wolves here, the vermin 1000 yd south, the candles here again, then the boars 1000 yd south again: the guide
// leaves the area and comes back to it for the candles.
fn there_and_back() -> String {
	guide(
		&format!(
			"{}{}{}{}",
			kill("Wolves", 33, 299, 47.6, 45.1),
			kill("Vermin", 7, 6, 47.6, 95.0),
			kill("Candles", 60, 12, 47.6, 47.0),
			kill("Boars", 61, 13, 47.6, 95.0)
		),
		r#"["1:1"] = 33, ["2:1"] = 7, ["3:1"] = 60, ["4:1"] = 61"#,
	)
}

// The route planner walks 7 yd/s here (its own prices are in the sims): the stub takes world points.
const LOG_61: &str = r#"Polestar.Nav = { EstimateTravel = function(from, to)
	return ((from.wx - to.wx) ^ 2 + (from.wy - to.wy) ^ 2) ^ 0.5 / 7
end }
w.onQuest(61, { { required = 4, fulfilled = 0 } }, "Boars"); stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)"#;

#[test]
fn the_engine_counts_a_return_the_guide_comes_back_for_and_what_it_would_save() {
	let out = run(
		"",
		&there_and_back(),
		LOG_61,
		r#"Polestar.Set("behavior.returnMeasure", true); at(47.6, 45.1)
		local rc = Polestar.Engine.GetReturnCheck()
		local c = rc.list[1]
		emit({ rc.stats.looks, rc.stats.found, c and c.leaveStep, c and table.concat(c.steps, ","), c and c.saving > 90 })"#,
	);
	assert_eq!(out, vec![json!([1, 1, 2, "3", true])]);
}

#[test]
fn the_engine_counts_nothing_with_the_check_off() {
	let out = run("", &there_and_back(), LOG_61, r#"at(47.6, 45.1); emit(Polestar.Engine.GetReturnCheck().stats.looks)"#);
	assert_eq!(out, vec![json!(0)]);
}
