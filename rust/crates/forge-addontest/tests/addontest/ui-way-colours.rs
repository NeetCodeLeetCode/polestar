//! The colours of the route (addon/HopHopQuest/Core/Course/Colour.lua, Course.Look; switches fork.onTheWayToast and
//! fork.onTheWayList). The user's rule of 2026-12-03: blue is the main route, the guide's goal. Pink always means On the
//! way work, "while you are here, knock these out as you go": its map areas, its marks, the On the way block and its row
//! stripe, whether or not the arrow is on the line. Only the dotted line follows the arrow: pink while the arrow is on an
//! On the way line (taken by itself or picked by a click), else blue.
//!
//! The report that started it (2026-12-03): the player stood inside the area of an On the way row, and it was drawn in the
//! same colour as the guide's goal. The routing report now says what colour each surface got and why, and why the arrow
//! did or did not take each row.
//!
//! The world is ui-on-the-way-fx.rs's: the wolves (the live step) are 25 map percent away, the vermin of step 2 and the
//! candles of step 3 (two spawn areas) lie 2 map percent apart.

use forge_addontest::{emitted, Addon, RunAddon, TEST_PACK, TEST_SOURCE};
use serde_json::Value;

const WORLD: &str = r#"
local w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.level = 5
w.zone, w.subzone = "Elwynn Forest", ""
w.moveTo(1429, 47.6, 37.6)
w.onQuest(33, { 8 }, "Wolves Across the Border")
w.onQuest(7, { { required = 10, fulfilled = 8 } }, "Kobold Camp Cleanup")
w.onQuest(60, { { text = "Large Candle: 1/3", type = "item", required = 3, fulfilled = 1 } }, "Candles")
"#;

// 1 (live) kill 8 wolves in two spawn areas · 2 kill 10 vermin (8 done) · 3 collect 3 candles (1 done) in two spawn areas.
const GUIDE: &str = r#"
HopHopQuest.RegisterGuide({
	id = "test/colours", pack = "test", title = "Colours", minLevel = 1, maxLevel = 10,
	steps = {
		{ title = "Wolves", goals = { { t = "kill", target = "Young Wolf", npc = 299, count = 8, quest = 33, oi = 1, map = 1429, x = 60, y = 60,
			spots = { { x = 60, y = 60, r = 15, n = 3 }, { x = 61, y = 62, r = 10, n = 2 } } } } },
		{ title = "Vermin", goals = { { t = "kill", target = "Kobold Vermin", npc = 6, count = 10, quest = 7, oi = 1, map = 1429, x = 47.6, y = 35.1,
			spots = { { x = 47.6, y = 35.1, r = 12, n = 3 }, { x = 46.0, y = 36.5, r = 8, n = 2 } } } } },
		{ title = "Candles", goals = { { t = "collect", item = 772, itemName = "Large Candle", count = 3, quest = 60, oi = 1, map = 1429, x = 52.0, y = 35.1,
			spots = { { x = 52.0, y = 35.1, r = 15, n = 3 }, { x = 53.0, y = 36.0, r = 10, n = 2 } } } } },
	},
})
"#;

const HELPERS: &str = r#"
local w = stub.world
local E, N, Pins, C = HopHopQuest.Engine, HopHopQuest.Nav, HopHopQuest.Pins, HopHopQuest.Course
local H = HopHopQuest.UI.GuideFrame.parts.here
local function same(a, b) return math.abs(a[1] - b[1]) < 0.02 and math.abs(a[2] - b[2]) < 0.02 and math.abs(a[3] - b[3]) < 0.02 end
local pink, blue = { HopHopQuest.Theme.Color("detour") }, { N.RGB("arrow") }
-- What colour the areas (the pins that are areaOnly) of a layer wear: "pink", "blue", "other", or false for none.
function areas(layer)
	local out
	for _, p in ipairs(Pins.GetLayer(layer) or {}) do
		if p.areaOnly then
			local k = same(p.color, pink) and "pink" or same(p.color, blue) and "blue" or "other"
			if out and out ~= k then k = "mixed" end
			out = k
		end
	end
	return out or false
end
function marks(layer)
	local out
	for _, p in ipairs(Pins.GetLayer(layer) or {}) do
		if not p.areaOnly then out = same(p.color, pink) and "pink" or same(p.color, blue) and "blue" or "other" end
	end
	return out or false
end
function look() return { areas = areas("nav.areas"), goalAreas = areas("nav.goalAreas"), hereAreas = areas("nav.hereAreas"), hereMarks = marks("nav.here"),
	owner = C.Owner(), class = C.Colour() } end
-- The routing report's colour lines (UI/RoutingReportColours.lua): the "Colours" head, the surfaces under it, then the rows.
function report()
	local out, on = {}, false
	for _, l in ipairs(HopHopQuest.UI.RoutingReport.Lines()) do
		if l:find("^Colours") or l:find("^On the way rows") then on = true elseif not l:find("^  %S") or l:find("^  %d") then on = false end
		if on then out[#out + 1] = l end
	end
	return out
end
function listRow(q) for i, v in ipairs(E.GetWhileHereList()) do if v.quest == q then return i end end end
function walkIsPink() return same({ HopHopQuest.RouteLines.WalkColor() }, pink) end
"#;

fn run(script: &str) -> Vec<Value> {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: WORLD.into(),
		addons: vec![Addon::name("HopHopQuest")],
		saved: vec![("HopHopQuest".into(), r#"HopHopQuestCharDB = { schema = 1, guide = "test/colours" }"#.into())],
		script: [TEST_PACK, TEST_SOURCE, GUIDE, r#"HopHopQuest.Set("behavior.whileHereRadius", 400)"#, "stub.login()", r#"stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)"#, HELPERS, script]
			.join("\n"),
		..Default::default()
	})
}

const AIM_OFF: &str = r#"HopHopQuest.Set("behavior.whileHereAim", false); stub.advance(1.1)"#;

// The report of 2026-12-03: an On the way row's area drawn like the main route. Pink for On the way work, before the arrow
// is on it, while the arrow is on it and after; blue for the guide's goal; the dotted line pink only while the arrow is on
// the line.
#[test]
fn an_on_the_way_area_is_pink_whether_or_not_the_arrow_is_on_it_and_the_guides_goal_stays_blue() {
	let out = run(&format!(
		r#"
		{AIM_OFF}
		emit({{ look = look(), walk = walkIsPink() }})
		E.AimWhileHere(listRow(60)); stub.advance(1.2)
		emit({{ look = look(), walk = walkIsPink() }})
		E.AimGoal(1, 1); stub.advance(1.2)
		emit({{ look = look(), walk = walkIsPink() }})"#
	));
	let guide = &out[0]["look"];
	assert_eq!((guide["owner"].as_str(), guide["class"].as_str()), (Some("guide"), Some("normal")), "{out:?}");
	assert_eq!(guide["areas"], "blue", "the guide's goal is the main route, blue: {out:?}");
	assert_eq!(guide["hereAreas"], "pink", "an On the way area is pink before the arrow is on it: {out:?}");
	assert_eq!(guide["hereMarks"], "pink", "and so are its marks: {out:?}");
	assert_eq!(out[0]["walk"], false, "the dotted line is blue while the arrow is on the guide's goal: {out:?}");
	let line = &out[1]["look"];
	assert_eq!(line["owner"], "picked", "{out:?}");
	assert_eq!(line["areas"], "pink", "the line the arrow is on keeps its pink: {out:?}");
	assert_eq!(out[1]["walk"], true, "the dotted line is pink while the arrow is on an On the way line: {out:?}");
	let back = &out[2]["look"];
	assert_eq!((back["areas"].as_str(), back["hereAreas"].as_str()), (Some("blue"), Some("pink")), "{out:?}");
	assert_eq!(out[2]["walk"], false, "{out:?}");
}

// The arrow takes the line by itself: the same colours as a click.
#[test]
fn a_line_the_arrow_takes_by_itself_keeps_the_pink() {
	let out = run(r#"
		HopHopQuest.Set("behavior.whileHereAim", true); stub.advance(1.5)
		emit({ look = look(), walk = walkIsPink() })"#);
	assert_eq!(out[0]["look"]["owner"], "took", "{out:?}");
	assert_eq!(out[0]["look"]["areas"], "pink", "{out:?}");
	assert_eq!(out[0]["walk"], true, "{out:?}");
}

// With both switches off nothing is pink: the older look, the accent.
#[test]
fn with_the_switches_off_the_on_the_way_areas_keep_the_older_accent() {
	let out = run(&format!(
		r#"
		HopHopQuest.Set("fork.onTheWayToast", false); HopHopQuest.Set("fork.onTheWayList", false)
		{AIM_OFF}
		emit(look())"#
	));
	assert_eq!(out[0]["hereAreas"], "blue", "the accent, which is the arrow's colour by default: {out:?}");
	assert_eq!(out[0]["hereMarks"], "blue", "{out:?}");
}

// The On the way block wears the pink (it wore the accent), a faint pink shade over all of it whatever row is picked, with the list on; the accent with it off.
#[test]
fn the_on_the_way_block_wears_the_pink_and_gives_it_back_with_the_list_off() {
	let out = run(&format!(
		r#"
		{AIM_OFF}
		local d = H.psFx
		emit({{ bar = same({{ d.bar:GetVertexColor() }}, pink), rule = same({{ d.rule:GetVertexColor() }}, pink),
			edge = same({{ H.Edge:GetVertexColor() }}, pink), label = same({{ H.Label:GetTextColor() }}, pink),
			wash = same({{ d.wash:GetVertexColor() }}, pink) and d.wash:IsShown() }})
		HopHopQuest.Set("fork.onTheWayList", false); stub.advance(1.1); HopHopQuest.UI.WayFx.Fill(H)
		local accent = {{ HopHopQuest.Nav.RGB("accent") }}
		emit({{ bar = d.bar:IsShown(), wash = d.wash:IsShown(), edge = same({{ H.Edge:GetVertexColor() }}, pink), label = same({{ H.Label:GetTextColor() }}, pink),
			labelAccent = same({{ H.Label:GetTextColor() }}, accent) }})"#
	));
	assert_eq!(out[0], serde_json::json!({ "bar": true, "rule": true, "edge": true, "label": true, "wash": true }), "{out:?}");
	assert_eq!(out[1], serde_json::json!({ "bar": false, "wash": false, "edge": false, "label": false, "labelAccent": true }), "{out:?}");
}

// The report names the colour that is drawn, never the colour the design hopes for: the test world's accent is gold, so the
// main route is "gold" in it, not "blue".
// The report says what colour each surface got and why, and why the arrow did or did not take each row.
#[test]
fn the_report_says_each_surface_s_colour_and_why_and_why_the_arrow_did_not_take_a_row() {
	let out = run(&format!(
		r#"
		{AIM_OFF}
		emit(report())
		E.AimWhileHere(listRow(60)); stub.advance(1.2)
		emit(report())
		E.AimGoal(1, 1); stub.advance(1.2)
		HopHopQuest.Set("behavior.whileHereAim", true); stub.advance(1.5)
		emit(report())"#
	));
	let text = |i: usize| out[i].as_array().unwrap().iter().map(|l| l.as_str().unwrap()).collect::<Vec<_>>().join("\n");
	let guide = text(0);
	assert!(guide.contains("Colours: On the way cues on"), "{guide}");
	assert!(guide.contains("map areas, On the way") && guide.contains("quest 60 pink") && guide.contains("On the way work is always pink"), "{guide}");
	assert!(guide.contains("map areas, guide and goals") && guide.contains("quest 33 gold") && guide.contains("the main route: the guide's goal"), "{guide}");
	assert!(guide.contains("dotted line, route line") && guide.contains("walk gold") && guide.contains("not an On the way line"), "{guide}");
	assert!(guide.contains("guide window, On the way block") && guide.contains("pink"), "{guide}");
	assert!(guide.contains("quest 60 (work)") && guide.contains("the arrow is not on it: Take nearby objectives is off"), "{guide}");
	let picked = text(1);
	assert!(picked.contains("walk pink") && picked.contains("the arrow is on an On the way line the player picked"), "{picked}");
	assert!(picked.contains("quest 60 (work)") && picked.contains("the player picked it"), "{picked}");
	assert!(picked.contains("guide window, row stripe") && picked.contains("quest 60 pink"), "{picked}");
	let took = text(2);
	assert!(took.contains("the arrow took it") && took.contains("the arrow is on an On the way line it took"), "{took}");
}

// The route colour the player set (nav.dotColor) tints every walk and wins over the pink, as a walk colour of their own
// does. The report said "pink" or the accent's colour for a line that was drawn white: it names what is drawn.
#[test]
fn the_report_names_the_route_colour_the_player_set_for_the_dotted_line() {
	let out = run(&format!(
		r#"
		{AIM_OFF}
		HopHopQuest.Set("nav.dotColor", "white"); stub.advance(0.6)
		emit({{ lines = report(), white = same({{ HopHopQuest.RouteLines.WalkColor() }}, {{ 1, 1, 1 }}) }})
		E.AimWhileHere(listRow(60)); stub.advance(1.2)
		emit({{ lines = report(), white = same({{ HopHopQuest.RouteLines.WalkColor() }}, {{ 1, 1, 1 }}) }})"#
	));
	for i in 0..2 {
		let text = out[i]["lines"].as_array().unwrap().iter().map(|l| l.as_str().unwrap()).collect::<Vec<_>>().join("\n");
		assert_eq!(out[i]["white"], true, "the player's colour is what is drawn: {out:?}");
		assert!(text.contains("walk the player's own colour, white") && text.contains("nav.dotColor"), "{text}");
		assert!(!text.contains("walk pink") && !text.contains("walk gold"), "{text}");
	}
}

// The On the way block's header keeps the pink, and the report keeps saying the block was drawn, when a layout puts the goal
// after the label and sets it in capitals (Atlas: "ON THE WAY  ·  → WITCHWING TALON") and mutes its colour. The window says
// which panel it is; the label's text is not a sign of it.
#[test]
fn the_block_s_header_keeps_the_pink_when_a_layout_rewrites_the_label() {
	let out = run(&format!(
		r#"
		{AIM_OFF}
		local muted = {{ HopHopQuest.Theme.Color("textMuted") }}
		H.Label:SetText("ON THE WAY  \194\183  \226\134\146 WITCHWING TALON"); H.Label:SetTextColor(muted[1], muted[2], muted[3], 1)
		HopHopQuest.UI.WayFx.Fill(H)
		emit({{ label = same({{ H.Label:GetTextColor() }}, pink), report = report() }})
		H.Label:SetTextColor(muted[1], muted[2], muted[3], 1)
		HopHopQuest.UI.WayFx.PaintLabel(H)
		emit(same({{ H.Label:GetTextColor() }}, pink))"#
	));
	assert_eq!(out[0]["label"], true, "the header is pink after the block paints: {out:?}");
	let text = out[0]["report"].as_array().unwrap().iter().map(|l| l.as_str().unwrap()).collect::<Vec<_>>().join("\n");
	assert!(text.contains("guide window, On the way block") && text.contains("bar, rule and header pink"), "{text}");
	assert_eq!(out[1], true, "a layout that mutes the heading asks for the pink again: {out:?}");
}
