'use strict';
// The On the way panel's heading in the Standard window names the goal the work is on the way to (Engine.WayTo), in the
// main route's colour, as Atlas's card does (UI.WayHead, UI/OnTheWayList.lua): "On the way  ·  → Witchwing Talon"
// ("->" in a face without "→", Theme.Arrow). A long goal
// is cut at a word; one that cannot be cut, or no goal, leaves the label alone; the heading follows the arrow; with the
// list switch off the panel keeps its old name.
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
HopHopQuest.RegisterGuide({ id = "test/head", pack = "test", title = "Head", minLevel = 1, maxLevel = 20,
	steps = { { goals = { { t = "goto", map = 1429, x = 0.40, y = 0.30, text = "Go to the hill" } } } } })
stub.login()
stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)
HopHopQuest.Set("ui.shown", true)
local GF, E = HopHopQuest.UI.GuideFrame, HopHopQuest.Engine
E.GetWhileHereList = function()
	return { { step = 1, index = 1, here = "goal", t = "kill", hereText = "Collect Plainstrider Kidney", yards = 140 } }
end
local TO = "Witchwing Talon"
E.WayTo = function() return TO end
local function draw() GF.Layout(); if GF.Render then GF.Render() end; GF.HereChanged(); stub.advance(1) end
local function head()
	local t = GF.here.Label:GetText() or ""
	return (t:gsub("|c%x%x%x%x%x%x%x%x", ""):gsub("|r", ""))
end
draw()
${script}`,
}).emitted[0];

test("the Standard window's On the way heading names the goal it is on the way to, short, and follows the arrow", () => {
	const out = run(`
local out = { head() }
TO = "Kreenig Snarlsnout's Tusk of the Far Hills"; draw(); out[2] = head()
TO = "Supercalifragilisticexpialidocious"; draw(); out[3] = head()
TO = nil; draw(); out[4] = head()
TO = "Witchwing Talon"; draw()
TO = "Serena Bloodfeather"; HopHopQuest.Fire("WAYPOINT_CHANGED"); stub.advance(0.1)
out[5] = head()
HopHopQuest.Set("fork.onTheWayList", false); draw(); out[6] = head()
out[7] = HopHopQuest.Theme.Arrow((GF.here.Label:GetFont()))
emit(out)`);
	const label = out[3];
	const arrow = out[6]; // "→" in a face that has it, "->" in the game font (Theme.Arrow)
	assert.equal(label, 'On the way', 'no goal: the label alone');
	assert.equal(out[0], `${label}  ·  ${arrow} Witchwing Talon`);
	assert.equal(out[1], `${label}  ·  ${arrow} Kreenig Snarlsnout's…`, 'cut at a word');
	assert.equal(out[2], label, 'a word too long to cut names no goal');
	assert.equal(out[4], `${label}  ·  ${arrow} Serena Bloodfeather`, 'the heading follows the arrow');
	assert.equal(out[5], "While you're here", 'with the list off the panel keeps its old name and names no goal');
});
