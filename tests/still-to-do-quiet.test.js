'use strict';
// The Still to do block, quiet (UI/StillHush.lua, switch fork.worthIt for the verdicts):
// 1. rows not worth the trip fold into one line ("1 more, not worth it", or "2 quests, none worth it"); a row with no
//    verdict never folds; a click lists them and a click again folds them;
// 2. a close of the block holds across steps until a quest comes that it did not hold, or one that was not worth the trip becomes
//    worth it; the heading then says why. The Atlas card's × closed it for the step only, so every step brought it back.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

const ATLAS = { name: 'HopHopQuest_Skins', files: ['Skins/Atlas/Atlas.lua', 'Layouts/Atlas/Atlas.lua'] };

const SETUP = `
w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.moveTo(1429, 48, 42)
HopHopQuest.RegisterPack({ addon = "HopHopQuest_Test", id = "test", format = 1, title = "Test", author = "Test", version = "1", license = "MIT" })
HopHopQuest.Set("behavior.suggestFrom", "test")
HopHopQuest.RegisterGuide({ id = "test/quiet", pack = "test", title = "Quiet", minLevel = 1, maxLevel = 20,
	steps = { { goals = { { t = "goto", map = 1429, x = 0.40, y = 0.30, text = "Go to the hill" } } },
		{ goals = { { t = "goto", map = 1429, x = 0.45, y = 0.30, text = "Go to the mill" } } } } })
stub.login()
stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)
HopHopQuest.Set("ui.shown", true)
local GF, E, T, UI = HopHopQuest.UI.GuideFrame, HopHopQuest.Engine, HopHopQuest.Theme, HopHopQuest.UI
local BEHIND = {
	{ quest = 100, title = "Wolves Across the Border", zone = "Elwynn Forest", yards = 410, worth = 2.1, tripSecs = 180, step = 1, goal = 1 },
	{ quest = 101, title = "Bounty on Garrick Padfoot", zone = "Westfall", yards = 900, worth = 0.6, tripSecs = 420, step = 1, goal = 1 },
	{ quest = 102, title = "The Fargodeep Mine", zone = "Elwynn Forest", yards = 150, step = 1, goal = 1 },
}
E.GetAlong = function() return {} end
E.GetBehind = function() return BEHIND end
local CARRIED = {}
HopHopQuest.RoutePlan.Carried = function() return CARRIED end
local function draw() GF.Layout(); if GF.Render then GF.Render() end; GF.Layout(); stub.advance(1); GF.Layout() end
local function plain(s) return ((s or ""):gsub("|c%x%x%x%x%x%x%x%x", ""):gsub("|r", "")) end
local function along() return GF.parts and GF.parts.along or T.GuideParts().along end
local function view()
	local a, out = along(), {}
	for _, r in ipairs({ a:GetChildren() }) do
		if r:IsShown() and rawget(r, "Text") then out[#out + 1] = plain(r.Text:GetText()) end
	end
	table.sort(out)
	return { shown = a:IsShown(), label = plain(a.Label:GetText()), rows = out }
end`;

const run = (script, addons = ['HopHopQuest']) => runAddon({ stubs: ['stub_world.lua'], addons, script: `${SETUP}\n${script}` }).emitted[0];

test('rows not worth the trip fold into one line, a row with no verdict stays, and a click lists and folds them', () => {
	const out = run(`
draw()
local a = view()
local fold
for _, r in ipairs({ along():GetChildren() }) do if r:IsShown() and rawget(r, "psMore") then fold = r end end
fold:Click(); draw()
local b = view()
fold = nil
for _, r in ipairs({ along():GetChildren() }) do if r:IsShown() and rawget(r, "psMore") then fold = r end end
fold:Click(); draw()
emit({ a, b, view() })`);
	const [folded, open, again] = out;
	assert.equal(folded.label, 'Still to do');
	assert.deepEqual(folded.rows, [
		'1 more, not worth it',
		'“The Fargodeep Mine”, back in Elwynn Forest, 150 yd',
		'“Wolves Across the Border”, back in Elwynn Forest, 410 yd · worth it, 2.1x',
	].sort());
	assert.ok(open.rows.some((t) => t.startsWith('“Bounty on Garrick Padfoot”') && t.endsWith('not worth it')), open.rows.join(' | '));
	assert.ok(open.rows.includes('Hide these again'));
	assert.deepEqual(again.rows, folded.rows, 'a click again folds them');
});

test('with no row worth the trip the block is one line', () => {
	const out = run(`
BEHIND = { BEHIND[2], { quest = 103, title = "Cleanup", zone = "Elwynn Forest", yards = 60, worth = 0.2, tripSecs = 300, step = 1, goal = 1 } }
draw()
emit(view())`);
	assert.deepEqual(out.rows, ['2 quests, none worth it']);
	assert.equal(out.label, 'Still to do');
});

test('a close holds across steps and comes back for a new quest or a worth, saying why (until the step changes)', () => {
	const out = run(`
T.SetLayout("atlas")
draw()
local steps = {}
local function up() return view().label:upper() end
UI.StillHush.Close(); draw()
steps.closed = view().shown
E.Goto(2); stub.advance(0.6); draw()
steps.nextStep = view().shown
-- A quest goes away: nothing comes back.
local keep = BEHIND
BEHIND = { BEHIND[1], BEHIND[2] }; draw()
steps.goneQuest = view().shown
-- A worth that falls on a quest it held: nothing comes back.
BEHIND = { { quest = 100, title = "Wolves Across the Border", zone = "Elwynn Forest", yards = 410, worth = 1.0, tripSecs = 180, step = 1, goal = 1 }, keep[2] }; draw()
steps.fell = view().shown
-- A quest it did not hold comes.
BEHIND = { keep[1], keep[2], { quest = 104, title = "Fresh Work", zone = "Elwynn Forest", yards = 60, worth = 0.3, tripSecs = 300, step = 1, goal = 1 } }; draw()
local fresh = up()
E.Goto(1); stub.advance(0.6); draw()
local later = up()
UI.StillHush.Close(); draw()
steps.closedAgain = view().shown
-- A quest that was not worth it becomes worth it.
BEHIND = { keep[1], { quest = 101, title = "Bounty on Garrick Padfoot", zone = "Westfall", yards = 900, worth = 2.4, tripSecs = 420, step = 1, goal = 1 }, BEHIND[3] }; draw()
emit({ steps, fresh, later, up(), view().shown })`, ['HopHopQuest', ATLAS]);
	const [steps, fresh, later, worth, worthShown] = out;
	assert.deepEqual(steps, { closed: false, nextStep: false, goneQuest: false, fell: false, closedAgain: false });
	assert.equal(fresh, 'STILL TO DO  ·  NEW QUEST LEFT BEHIND');
	assert.equal(later, 'STILL TO DO', 'the reason goes when the step changes');
	assert.equal(worthShown, true);
	assert.equal(worth, 'STILL TO DO  ·  NOW WORTH IT');
});

test('a close keeps the Along the way rows, and the Standard window (no ×) never hushes', () => {
	const out = run(`
E.GetAlong = function() return { { index = 1, title = "Wolves", goals = { { index = 1, step = 1, t = "kill", text = "Kill Plainstrider", status = "active", progress = { cur = 3, max = 7 }, map = 1429, x = 0.5, y = 0.5 } } } } end
T.SetLayout("atlas")
draw()
UI.StillHush.Close(); draw()
local hushed = view()
T.SetLayout(false); draw()
UI.StillHush.Close(); draw()
emit({ hushed, view().shown })`, ['HopHopQuest', ATLAS]);
	const [hushed, standardShown] = out;
	assert.equal(hushed.shown, true, 'the along rows stay');
	assert.equal(hushed.label.toLowerCase(), 'along the way');
	assert.ok(hushed.rows.some((t) => t.startsWith('Kill Plainstrider')) && hushed.rows.length === 1, hushed.rows.join(' | '));
	assert.equal(standardShown, true, 'a layout with no × never hides the rows');
});

test("Atlas: the card's × holds across steps (it used to close the card for the step only)", () => {
	const out = run(`
T.SetLayout("atlas")
draw()
local card = along():GetParent()
local before = view().shown
card.Close:Click(); draw()
local closed = along():IsShown() and view().shown
E.Goto(2); stub.advance(0.6); draw()
local next = along():IsShown() and view().shown
emit({ before, closed, next, E.GetStepIndex() })`, ['HopHopQuest', ATLAS]);
	assert.deepEqual(out, [true, false, false, 2], 'the guide moved to step 2');
});
