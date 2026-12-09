'use strict';
// A close that holds (UI/CloseHold.lua, one rule for the Atlas cards Still to do, On the way and Optional): the × keeps the card
// shut across steps until new work comes, and the heading then says why. Each card's × closed it for the step only, so the
// next step, or a visit back, brought it back and the player pressed × again.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

const ATLAS = { name: 'HopHopQuest_Skins', files: ['Skins/Atlas/Atlas.lua', 'Layouts/Atlas/Atlas.lua'] };

const GUIDE = `
w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.moveTo(1429, 48, 42)
HopHopQuest.RegisterPack({ addon = "HopHopQuest_Test", id = "test", format = 1, title = "Test", author = "Test", version = "1", license = "MIT" })
HopHopQuest.Set("behavior.suggestFrom", "test")
HopHopQuest.RegisterGuide({
	id = "test/hold", pack = "test", title = "Cards", minLevel = 1, maxLevel = 20,
	steps = {
		{ goals = {
			{ t = "goto", map = 1429, x = 0.40, y = 0.30, text = "Go to the hill" },
			{ t = "goto", map = 1429, x = 0.497, y = 0.394, optional = true },
		} },
		{ goals = { { t = "goto", map = 1429, x = 0.2, y = 0.2 } } },
	},
})
stub.login()
stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)
local T, GF, E, Nav = HopHopQuest.Theme, HopHopQuest.UI.GuideFrame, HopHopQuest.Engine, HopHopQuest.Nav
E.GetAlong = function()
	return { { index = 1, title = "Wolves", goals = {
		{ index = 1, step = 1, t = "loot", text = "Collect Stringy Wolf Meat", status = "active", optional = true, progress = { cur = 2, max = 10 }, map = 1429, x = 0.48, y = 0.44 },
		{ index = 2, step = 1, t = "kill", text = "Kill Plainstrider", status = "active", progress = { cur = 3, max = 7 }, map = 1429, x = 0.5, y = 0.5 },
		{ index = 3, step = 1, t = "loot", text = "Collect Shiny Junk from Junk Pile by the road to the south of the farm", status = "active", map = 1429, x = 0.52, y = 0.5 },
	} } }
end
HopHopQuest.Set("ui.shown", true)
HopHopQuest.Set("ui.width", 280)
T.SetLayout("atlas")
local function draw()
	GF.Layout()
	if GF.Render then GF.Render() end
	GF.Layout()
	stub.advance(1)
	GF.Layout()
end
draw()
local parts = T.GuideParts()
local stack
for _, c in ipairs({ parts.window:GetChildren() }) do if rawget(c, "cards") then stack = c end end
-- A row's target underline: the shown texture under its text, if any.
local function underlined(r)
	for _, t in ipairs({ r:GetRegions() }) do
		if t:GetObjectType() == "Texture" and t:IsShown() and t:GetHeight() <= 1.5 and t:GetWidth() >= 8 then
			local _, rel = t:GetPoint(1)
			if rel == r.Text then return true end
		end
	end
	return false
end
-- A row's target mark: the core's mark shown with its light (GuideFrame.MarkRow).
local function lit(r)
	local m = rawget(r, "Mark")
	local l = m and rawget(m, "psLit")
	return (m and m:IsShown() and l and l:IsShown()) and true or false
end
local function aimed(r) return { lit = lit(r), line = underlined(r) } end`;


const run = (script) => runAddon({
	stubs: ['stub_world.lua'],
	addons: ['HopHopQuest', ATLAS],
	script: `${GUIDE}\n${script}`,
}).emitted[0];

test('the On the way card holds its close across steps, and comes back for new work saying why', () => {
	const out = run(`
local ROWS = {
	{ step = 2, index = 1, here = "goal", t = "kill", hereText = "Kill Kobold Vermin", yards = 40 },
	{ step = 2, index = 2, here = "goal", t = "kill", hereText = "Kill Young Wolf", yards = 90 },
}
E.GetWhileHereList = function() return ROWS end
E.GetAlong = function() return {} end
local function fill() GF.FillHere(E); draw() end
fill()
local r = {}
r.before = parts.here:IsShown()
parts.here:GetParent().Close:Click(); draw()
r.closed = parts.here:IsShown()
E.Goto(2); stub.advance(0.6); fill()
r.nextStep = parts.here:IsShown()
E.Goto(1); stub.advance(0.6); fill()
r.back = parts.here:IsShown()
-- A row goes away: nothing comes back.
ROWS = { ROWS[1] }; fill()
r.gone = parts.here:IsShown()
-- Work that the card did not hold comes.
ROWS = { ROWS[1], { step = 3, index = 1, here = "goal", t = "kill", hereText = "Kill Boar", yards = 30 } }; fill()
r.fresh = parts.here:IsShown()
r.label = parts.here.Label:GetText()
emit(r)`);
	assert.deepEqual([out.before, out.closed, out.nextStep, out.back, out.gone, out.fresh], [true, false, false, false, false, true], JSON.stringify(out));
	assert.match(out.label, /NEW WORK/);
});

test('the On the way card forgets a row that is away for a while, so it counts as new when it returns', () => {
	const out = run(`
local ROWS = { { step = 2, index = 1, here = "goal", t = "kill", hereText = "Kill Kobold Vermin", yards = 40 } }
E.GetWhileHereList = function() return ROWS end
E.GetAlong = function() return {} end
local function fill() GF.FillHere(E); draw() end
fill()
parts.here:GetParent().Close:Click(); draw()
local r = {}
local keep = ROWS
ROWS = {}; fill()
stub.advance(60); fill()
ROWS = keep; fill()
r.soon = parts.here:IsShown()
ROWS = {}; fill()
stub.advance(200); fill()
ROWS = keep; fill()
r.late = parts.here:IsShown()
emit(r)`);
	assert.deepEqual(out, { soon: false, late: true });
});

test('the Optional card holds its close, also when the step is visited again', () => {
	const out = run(`
E.GetAlong = function() return {} end
local r = {}
r.before = stack.opt:IsShown()
stack.opt:GetParent().Close:Click(); draw()
r.closed = stack.opt:IsShown()
E.Goto(2); stub.advance(0.6); draw()
E.Goto(1); stub.advance(0.6); draw()
r.back = stack.opt:IsShown()
emit(r)`);
	assert.deepEqual(out, { before: true, closed: false, back: false });
});

test('the Standard window has no ×, so nothing hushes', () => {
	const out = run(`
local ROWS = { { step = 2, index = 1, here = "goal", t = "kill", hereText = "Kill Kobold Vermin", yards = 40 } }
E.GetWhileHereList = function() return ROWS end
E.GetAlong = function() return {} end
T.SetLayout(false)
GF.FillHere(E); draw()
local hold = HopHopQuest.UI.CloseHold.For("here")
emit({ has = hold:Has(), closable = HopHopQuest.UI.CloseHold.Closable(), shown = GF.here:IsShown() })`);
	assert.deepEqual(out, { has: false, closable: false, shown: true });
});
