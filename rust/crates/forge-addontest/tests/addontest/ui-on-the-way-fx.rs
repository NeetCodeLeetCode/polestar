//! The On the way list's look and its one-shot sweep (addon/Polestar/UI/OnTheWayFx.lua, fork switch
//! fork.onTheWayList): the panel wears a bar, a glow and a header rule; a row that comes new gets one sweep of light,
//! the row the arrow takes one in the detour colour; nothing sweeps as the panel comes in, in combat, with reduced
//! motion or with the switch off; nothing runs per frame (no OnUpdate on what the look makes).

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
Polestar.RegisterGuide({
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
local E, GF = Polestar.Engine, Polestar.UI.GuideFrame
local H = GF.parts.here
local function plays(r) return r and r.psSweep and r.psSweep.group.plays or 0 end
local function all() local o = {}; for i, r in ipairs(H.Rows) do o[i] = plays(r) end; return o end
local function dress() local d = H.psFx; return d and { bar = d.bar:IsShown(), glow = d.glow:IsShown(), rule = d.rule:IsShown() } or false end
"#;

fn run(script: &str) -> Vec<Value> {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: WORLD.into(),
		addons: vec![Addon::name("Polestar")],
		saved: vec![("Polestar".into(), r#"PolestarCharDB = { schema = 1, guide = "test/here" }"#.into())],
		script: [TEST_PACK, TEST_SOURCE, GUIDE, r#"Polestar.Set("behavior.whileHereRadius", 60)"#, "stub.login()", r#"stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)"#, HELPERS, script].join("\n"),
		..Default::default()
	})
}

// Near the vermin only (60 yd): one row. Widening the radius brings the candles in as a second row.
const NEAR: &str = r#"w.moveTo(1429, 47.6, 37.6); stub.advance(1.1)"#;
const WIDEN: &str = r#"Polestar.Set("behavior.whileHereRadius", 400); stub.advance(1.1)"#;

#[test]
fn the_panel_is_dressed_and_a_new_row_sweeps_once_but_the_row_that_opened_the_panel_does_not() {
	let out = run(&format!(
		r#"
		{NEAR}
		emit({{ rows = #H.Rows, dress = dress(), plays = all() }})
		{WIDEN}
		emit({{ rows = #H.Rows, plays = all() }})
		stub.advance(1.1)
		emit({{ plays = all() }})
	"#
	));
	assert_eq!(out[0]["dress"], json!({ "bar": true, "glow": true, "rule": true }), "the dress shows: {out:?}");
	assert_eq!(out[0]["plays"], json!([0]), "no sweep as the panel comes in: {out:?}");
	assert_eq!(out[1]["rows"], 2, "the candles joined: {out:?}");
	let p = out[1]["plays"].as_array().unwrap();
	assert_eq!(p.iter().map(|n| n.as_i64().unwrap()).sum::<i64>(), 1, "exactly one new row sweeps once: {out:?}");
	assert_eq!(out[2]["plays"], out[1]["plays"], "a later fill with the same rows sweeps nothing: {out:?}");
}

#[test]
fn no_sweep_with_reduced_motion_in_combat_or_the_switch_off_and_no_dress_with_the_switch_off() {
	let out = run(&format!(
		r#"
		{NEAR}
		Polestar.Set("ui.reduceMotion", true)
		{WIDEN}
		emit({{ reduced = all(), dress = dress() }})
		Polestar.Set("ui.reduceMotion", false)
		Polestar.Set("behavior.whileHereRadius", 60); stub.advance(1.1)
		stub.inCombat = true
		{WIDEN}
		emit({{ combat = all() }})
		stub.inCombat = false
		Polestar.Set("behavior.whileHereRadius", 60); stub.advance(1.1)
		Polestar.Set("fork.onTheWayList", false)
		{WIDEN}
		emit({{ off = all(), dress = dress() }})
	"#
	));
	assert_eq!(out[0]["reduced"].as_array().unwrap().iter().map(|n| n.as_i64().unwrap()).sum::<i64>(), 0, "reduced motion: {out:?}");
	assert_eq!(out[0]["dress"], json!({ "bar": true, "glow": true, "rule": true }), "the dress stays: {out:?}");
	assert_eq!(out[1]["combat"].as_array().unwrap().iter().map(|n| n.as_i64().unwrap()).sum::<i64>(), 0, "combat: {out:?}");
	assert_eq!(out[2]["off"].as_array().unwrap().iter().map(|n| n.as_i64().unwrap()).sum::<i64>(), 0, "switch off: {out:?}");
	assert_eq!(out[2]["dress"], json!({ "bar": false, "glow": false, "rule": false }), "dress hidden with the switch off: {out:?}");
}

#[test]
fn the_bar_and_glow_breathe_while_shown_and_stop_with_reduced_motion_combat_or_the_switch_off() {
	let out = run(&format!(
		r#"
		{NEAR}
		local Fx = Polestar.UI.WayFx
		local function starts() local d = H.psFx; return (d.bar.psBreath and d.bar.psBreath.plays or 0) + (d.glow.psBreath and d.glow.psBreath.plays or 0) end
		local on = starts()
		Polestar.Set("ui.reduceMotion", true); Fx.Fill(H, true); local reduced = starts()
		Polestar.Set("ui.reduceMotion", false)
		stub.inCombat = true; Fx.Fill(H, true); local combat = starts(); stub.inCombat = false
		Polestar.Set("fork.onTheWayList", false); Fx.Fill(H, true)
		emit({{ on = on, reduced = reduced, combat = combat, off = starts() }})
	"#
	));
	// The stub's groups never report playing, so each fill with the breath allowed starts them again: the count must stop growing once quiet.
	let o = &out[0];
	assert!(o["on"].as_i64().unwrap() >= 2, "the breath started on both: {out:?}");
	assert!(o["reduced"] == o["on"] && o["combat"] == o["on"] && o["off"] == o["on"], "nothing starts while quiet or off: {out:?}");
}

// The white block: on a client whose SetGradient takes no colour objects, the glow stayed solid white over the rows.
#[test]
fn a_client_with_another_gradient_call_never_leaves_a_texture_solid_white() {
	let out = run(r#"
		local Fx = Polestar.UI.WayFx
		local function tex() return CreateFrame("Frame"):CreateTexture() end
		-- Older call: used with the alpha numbers.
		local a = tex(); local got
		a.SetGradientAlpha = function(_, ...) got = { ... } end
		Fx.Fade(a, 0.1, 0.2, 0.3, 0.4, 0)
		-- A SetGradient that rejects the colour objects: the flat tint, with a low alpha.
		local b = tex(); b.SetGradientAlpha = false; b.SetGradient = function() error("bad argument") end
		Fx.Fade(b, 0.1, 0.2, 0.3, 0.4, 0)
		local bv = { b:GetVertexColor() }
		-- No gradient call at all.
		local c = tex(); c.SetGradientAlpha = false; c.SetGradient = false; Fx.Fade(c, 0.1, 0.2, 0.3, 0.4, 0)
		local cv = { c:GetVertexColor() }
		emit({ got = got, b = bv, c = cv })
	"#);
	assert_eq!(out[0]["got"], json!(["HORIZONTAL", 0.1, 0.2, 0.3, 0.4, 0.1, 0.2, 0.3, 0]), "the older call gets the numbers: {out:?}");
	for k in ["b", "c"] {
		let v = out[0][k].as_array().unwrap();
		assert_eq!(v[3].as_f64().unwrap(), 0.2, "{k}: a flat tint at the mean alpha, not opaque: {out:?}");
		assert!(v[0].as_f64().unwrap() < 0.5, "{k}: not white: {out:?}");
	}
}

#[test]
fn the_look_runs_nothing_per_frame() {
	let out = run(&format!(
		r#"
		{NEAR}
		{WIDEN}
		local d, count = H.psFx, 0
		for _, t in pairs({{ d.bar, d.glow, d.rule }}) do if t.GetScript and t:GetScript("OnUpdate") then count = count + 1 end end
		for _, r in ipairs(H.Rows) do
			local s = r.psSweep
			if s then
				local c = s.tex:GetParent()
				if c:GetScript("OnUpdate") then count = count + 1 end
			end
		end
		emit({{ onUpdate = count }})
	"#
	));
	assert_eq!(out[0]["onUpdate"], 0, "no OnUpdate on anything the look makes: {out:?}");
}
