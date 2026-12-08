//! The On the way list's look (addon/HopHopQuest/UI/OnTheWayFx.lua, fork switch fork.onTheWayList): a bar on the panel's
//! left edge and a rule under its header, nothing else. An earlier glow and sweep showed in game as a solid block over
//! the row text, so these tests hold the idle state of every texture the look makes: only the two small ones, each with
//! an explicit alpha, hidden with the switch off, none wide and opaque; the bar's breath stops in combat and with
//! reduced motion; nothing runs per frame.

use forge_addontest::{emitted, Addon, RunAddon, TEST_PACK, TEST_SOURCE};
use serde_json::{json, Value};

const WORLD: &str = r#"
local w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.level = 5
w.zone, w.subzone = "Elwynn Forest", ""
w.moveTo(1429, 47.6, 70.0) -- 700 yd from the vermin: nothing in reach at any radius
w.onQuest(33, { 8 }, "Wolves Across the Border")
w.onQuest(7, { { required = 10, fulfilled = 8 } }, "Kobold Camp Cleanup")
w.onQuest(60, { { text = "Large Candle: 1/3", type = "item", required = 3, fulfilled = 1 } }, "Candles")
"#;

// 1 (live) kill 8 wolves far away · 2 kill 10 vermin (8 done) at 47.6,35.1 · 3 collect 3 candles (1 done) in two
// spawn areas around 52,35.
const GUIDE: &str = r#"
HopHopQuest.RegisterGuide({
	id = "test/here", pack = "test", title = "Here", minLevel = 1, maxLevel = 10,
	steps = {
		{ title = "Wolves", goals = { { t = "kill", target = "Young Wolf", npc = 299, count = 8, quest = 33, oi = 1, map = 1429, x = 60, y = 60 } } },
		{ title = "Vermin", goals = { { t = "kill", target = "Kobold Vermin", npc = 6, count = 10, quest = 7, oi = 1, map = 1429, x = 47.6, y = 35.1 } } },
		{ title = "Candles", goals = { { t = "collect", item = 772, itemName = "Large Candle", count = 3, quest = 60, oi = 1, map = 1429, x = 52.0, y = 35.1,
			spots = { { x = 52.0, y = 35.1, r = 15, n = 3 }, { x = 53.0, y = 36.0, r = 10, n = 2 } } } } },
	},
})
"#;

const HELPERS: &str = r#"
local w = stub.world
local E, GF = HopHopQuest.Engine, HopHopQuest.UI.GuideFrame
local H = GF.parts.here
local function keys(t) local o = {}; for k in pairs(t) do o[#o + 1] = k end; table.sort(o); return o end
"#;

fn run(script: &str) -> Vec<Value> {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: WORLD.into(),
		addons: vec![Addon::name("HopHopQuest")],
		saved: vec![("HopHopQuest".into(), r#"HopHopQuestCharDB = { schema = 1, guide = "test/here" }"#.into())],
		script: [TEST_PACK, TEST_SOURCE, GUIDE, r#"HopHopQuest.Set("behavior.whileHereRadius", 60)"#, "stub.login()", r#"stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)"#, HELPERS, script]
			.join("\n"),
		..Default::default()
	})
}

const NEAR: &str = r#"w.moveTo(1429, 47.6, 37.6); stub.advance(1.1)"#;
const WIDEN: &str = r#"HopHopQuest.Set("behavior.whileHereRadius", 400); stub.advance(1.1)"#;

// Every texture the look makes, idle: only the bar, the rule and a faint wash behind the text, the first two narrow, with an explicit alpha under 1 for the
// rule and no wide opaque block, and no frame or sweep added to a row.
#[test]
fn the_look_makes_only_a_narrow_bar_and_a_faint_rule_and_adds_nothing_to_the_rows() {
	let out = run(&format!(
		r#"
		{NEAR}
		{WIDEN}
		local d = H.psFx
		local bar, rule, wash = {{ d.bar:GetVertexColor() }}, {{ d.rule:GetVertexColor() }}, {{ d.wash:GetVertexColor() }}
		local rowsClean = true
		for _, r in ipairs(H.Rows) do if r.psSweep ~= nil then rowsClean = false end end
		emit({{ made = keys(d), bar = {{ d.bar:IsShown(), d.bar:GetWidth(), bar[4] }}, rule = {{ d.rule:IsShown(), d.rule:GetHeight(), rule[4] }}, wash = {{ d.wash:IsShown(), wash[4], (d.wash:GetDrawLayer()) }}, rowsClean = rowsClean }})
	"#
	));
	let o = &out[0];
	assert_eq!(o["made"], json!(["bar", "rule", "wash"]), "no glow, no sweep: {out:?}");
	// The pink shade of the whole block (the user, 2026-12-03): faint, and behind the text.
	assert_eq!(o["wash"][0], true);
	assert!(o["wash"][1].as_f64().unwrap() > 0.0 && o["wash"][1].as_f64().unwrap() <= 0.15, "a faint wash: {out:?}");
	assert_eq!(o["wash"][2], "BACKGROUND", "behind the text: {out:?}");
	assert_eq!(o["bar"][0], true);
	assert!(o["bar"][1].as_f64().unwrap() <= 4.0, "the bar is narrow: {out:?}");
	assert!(o["bar"][2].as_f64().unwrap() > 0.0, "an explicit alpha: {out:?}");
	assert_eq!(o["rule"][0], true);
	assert!(o["rule"][1].as_f64().unwrap() <= 2.0, "the rule is thin: {out:?}");
	assert!(o["rule"][2].as_f64().unwrap() <= 0.6, "the rule is faint: {out:?}");
	assert_eq!(o["rowsClean"], true, "nothing is added to a row: {out:?}");
}

#[test]
fn with_the_switch_off_the_bar_and_rule_are_hidden() {
	let out = run(&format!(
		r#"
		{NEAR}
		HopHopQuest.Set("fork.onTheWayList", false)
		HopHopQuest.UI.WayFx.Fill(H)
		local d = H.psFx
		emit({{ bar = d.bar:IsShown(), rule = d.rule:IsShown() }})
	"#
	));
	assert_eq!(out[0], json!({ "bar": false, "rule": false }), "{out:?}");
}

#[test]
fn the_bars_breath_stops_with_reduced_motion_and_in_combat_and_restores_full_alpha() {
	let out = run(&format!(
		r#"
		{NEAR}
		local Fx = HopHopQuest.UI.WayFx
		local function starts() local d = H.psFx; return d.bar.psBreath and d.bar.psBreath.plays or 0 end
		local on = starts()
		HopHopQuest.Set("ui.reduceMotion", true); Fx.Fill(H); local reduced = starts()
		HopHopQuest.Set("ui.reduceMotion", false)
		stub.inCombat = true; Fx.Fill(H); local combat = starts(); stub.inCombat = false
		HopHopQuest.Set("fork.onTheWayList", false); Fx.Fill(H)
		emit({{ on = on, reduced = reduced, combat = combat, off = starts(), alpha = H.psFx.bar:GetAlpha() }})
	"#
	));
	let o = &out[0];
	// The stub's groups never report playing, so each fill with the breath allowed starts it again: the count must stop growing once quiet.
	assert!(o["on"].as_i64().unwrap() >= 1, "the breath started: {out:?}");
	assert!(o["reduced"] == o["on"] && o["combat"] == o["on"] && o["off"] == o["on"], "nothing starts while quiet or off: {out:?}");
	assert_eq!(o["alpha"], 1, "a stopped breath leaves the bar at full alpha: {out:?}");
}

#[test]
fn the_look_runs_nothing_per_frame() {
	let out = run(&format!(
		r#"
		{NEAR}
		local d, count = H.psFx, 0
		for _, t in pairs({{ d.bar, d.rule }}) do if t.GetScript and t:GetScript("OnUpdate") then count = count + 1 end end
		emit({{ onUpdate = count }})
	"#
	));
	assert_eq!(out[0]["onUpdate"], 0, "no OnUpdate on anything the look makes: {out:?}");
}
