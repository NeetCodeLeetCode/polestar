'use strict';
// A row of the On the way list says what to do with it (Core/WayVerdict.lua, UI.WayVerdict, UI.WayLine): "Now" when the arrow
// leads to it, "If passing" when the work is near the path but the planner does not stop for it (a wide objective too),
// "Later" when it fits after the next stop, no word for a row off the route or one the planner did not weigh. The word starts
// the row's line under it, and the compact window keeps that line (a word at the row's right end made the quest name
// wrap in a window of this size). The switch fork.onTheWayList turns it off.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

const run = (script) => runAddon({
	stubs: ['stub_world.lua'],
	addons: ['HopHopQuest'],
	script: `
w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.moveTo(1429, 48, 42)
HopHopQuest.RegisterPack({ addon = "HopHopQuest_Test", id = "test", format = 1, title = "Test", author = "Test", version = "1", license = "MIT" })
HopHopQuest.Set("behavior.suggestFrom", "test")
HopHopQuest.RegisterGuide({ id = "test/verdict", pack = "test", title = "Verdict", minLevel = 1, maxLevel = 20,
	steps = { { goals = { { t = "goto", map = 1429, x = 0.40, y = 0.30, text = "Go to the hill" } } } } })
stub.login()
stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)
HopHopQuest.Set("ui.shown", true)
local GF, E = HopHopQuest.UI.GuideFrame, HopHopQuest.Engine
local function row(extra)
	local v = { step = 1, index = 1, here = "goal", t = "kill", hereText = "Kill Razormane Geomancer", yards = 50 }
	for k, x in pairs(extra) do v[k] = x end
	return v
end
local rows = {}
E.GetWhileHereList = function() return rows end
local function draw() GF.Layout(); if GF.Render then GF.Render() end; GF.HereChanged(); stub.advance(1) end
local function subs()
	local out = {}
	for i = 1, #rows do
		local r = GF.here.Rows[i]
		out[i] = ((r.Sub:GetText() or ""):gsub("|c%x%x%x%x%x%x%x%x", ""):gsub("|r", "")) .. (r.Sub:IsShown() and "" or " [hidden]")
	end
	return out
end
${script}`,
}).emitted[0];

test("each row says what to do with it, read from the planner's answer", () => {
	const out = run(`
rows = {
	row({ wayLead = true, wayHeld = true, way = "now", waySecs = 0, waySub = "Right on your way" }),
	row({ way = "now", waySecs = 120, waySub = "On your way \\194\\183 +120 s" }),
	row({ wayWide = true, waySub = "Kill Bear as you meet them" }),
	row({ way = "later", wayLeg = 1, waySecs = 8, wayToName = "Marshal McBride", waySub = "On your way to Marshal McBride \\194\\183 +8 s" }),
	row({ way = "off", wayOff = true, waySub = "Off the route" }),
	row({ hereSub = "Kept for Barrens", way = "now", waySecs = 3 }),
	row({}),
}
draw()
emit(subs())`);
	assert.match(out[0], /^Now · then (→|->) Go to the hill$/, 'the row the arrow leads to, and on to the guide goal');
	assert.equal(out[1], 'If passing · +120 s', 'on the way, over what the planner stops for');
	assert.equal(out[2], 'If passing', 'a wide objective is worked as the player meets it');
	assert.equal(out[3], 'Later · on the way to Marshal McBride · +8 s');
	assert.equal(out[4], 'Off the route', 'off the route: dimmed, the row keeps its words');
	assert.equal(out[5], 'Kept for Barrens', 'a row with words of its own keeps them');
});

test("the compact window keeps the line, and the switch turns the words off", () => {
	const out = run(`
rows = { row({ way = "now", waySecs = 3, waySub = "On your way" }), row({}) }
HopHopQuest.Set("ui.compact", true); draw()
local out = { subs()[1], subs()[2] }
HopHopQuest.Set("fork.onTheWayList", false); draw()
out[3] = subs()[1]
emit(out)`);
	assert.equal(out[0], 'If passing · +3 s');
	assert.match(out[1], /\[hidden\]$/, 'a row without a verdict keeps the compact window one line');
	assert.doesNotMatch(out[2], /If passing/, 'with the list off the row keeps its old line');
});

test("the verdict's tooltip sentence carries the planner's seconds", () => {
	const out = run(`
local UI = HopHopQuest.UI
local _, _, tip = UI.WayVerdict(row({ way = "now", waySecs = 120 }))
local _, _, none = UI.WayVerdict(row({ way = "now", waySecs = 0.2 }))
emit({ tip, none })`);
	assert.match(out[0], /walk past it/);
	assert.match(out[0], /About 120 s\.$/);
	assert.doesNotMatch(out[1], /About/);
});

// The Now row says where the arrow goes after the row: "Now · then -> <guide goal>" (Engine.WayNext). With no goal to name, or
// one too long to cut, it keeps "the arrow leads here". The arrow is Theme.Arrow (the game font has no "→").
test('the Now row says where the arrow goes next, the guide goal, and keeps its old words with none', () => {
	const out = run(`
rows = { row({ wayLead = true, wayHeld = true, way = "now", waySecs = 0 }), row({ way = "now", waySecs = 120 }) }
local r = {}
E.WayNext = function() return "Vrang Wildgore" end
draw(); r.named = subs()
E.WayNext = function() return nil end
draw(); r.none = subs()
E.WayNext = function() return "Vrang Wildgore of the Burning Plains and the Barrens beyond" end
draw(); r.long = subs()
emit(r)`);
	assert.match(out.named[0], /^Now · then (→|->) Vrang Wildgore$/, out.named[0]);
	assert.equal(out.named[1], 'If passing · +120 s', 'only the Now row goes on to the goal');
	assert.equal(out.none[0], 'Now · the arrow leads here');
	assert.match(out.long[0], /^Now · then (→|->) Vrang Wildgore.*…$|^Now · the arrow leads here$/, out.long[0]);
});
