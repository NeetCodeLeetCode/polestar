'use strict';
// A Still to do row (fork.worthIt): its verdict is short ("worth it, 2.1x" green, "not worth it" muted), one rule for both
// layouts (UI.StillVerdict). Standard: the heading says "Still to do", so the row does not (it does when the heading is "Along
// the way"); the verdict ends the row. Atlas: the verdict is a line of its own under the quest, and the row may be three
// lines, so it is never cut.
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
HopHopQuest.RegisterGuide({ id = "test/still", pack = "test", title = "Still", minLevel = 1, maxLevel = 20,
	steps = { { goals = { { t = "goto", map = 1429, x = 0.40, y = 0.30, text = "Go to the hill" } } } } })
stub.login()
stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)
HopHopQuest.Set("ui.shown", true)
local GF, E, T = HopHopQuest.UI.GuideFrame, HopHopQuest.Engine, HopHopQuest.Theme
local ALONG = {}
E.GetAlong = function() return ALONG end
E.GetBehind = function()
	return {
		{ quest = 100, title = "Wolves Across the Border", zone = "Elwynn Forest", yards = 410, worth = 2.1, tripSecs = 180 },
		{ quest = 101, title = "Bounty on Garrick Padfoot", zone = "Westfall", yards = 900, worth = 0.6, tripSecs = 420 },
		{ quest = 102, title = "The Fargodeep Mine", zone = "Elwynn Forest", yards = 150 },
	}
end
HopHopQuest.RoutePlan.Carried = function() return {} end
local function draw() GF.Layout(); if GF.Render then GF.Render() end; GF.Layout(); stub.advance(1); GF.Layout() end
local function plain(s) return ((s or ""):gsub("|c%x%x%x%x%x%x%x%x", ""):gsub("|r", "")) end
local function rows(along)
	local out = {}
	for _, r in ipairs({ along:GetChildren() }) do
		if r:IsShown() and rawget(r, "Text") then out[#out + 1] = { text = plain(r.Text:GetText()), raw = r.Text:GetText(), lines = r.Text:GetMaxLines() } end
	end
	table.sort(out, function(a, b) return a.text < b.text end)
	return out
end`;

const run = (script, addons = ['HopHopQuest']) => runAddon({ stubs: ['stub_world.lua'], addons, script: `${SETUP}\n${script}` }).emitted[0];

test('Standard: the heading says Still to do, so a row ends in a short verdict and does not say it again', () => {
	const out = run(`
HopHopQuest.UI.StillHush.Toggle() -- the rows not worth the trip are folded by default (tests/still-to-do-quiet.test.js)
draw()
local along = GF.parts and GF.parts.along or T.GuideParts().along
emit({ label = along.Label:GetText(), rows = rows(along) })`);
	assert.equal(out.label, 'Still to do');
	const texts = out.rows.map((r) => r.text);
	assert.ok(texts.includes('“Wolves Across the Border”, back in Elwynn Forest, 410 yd · worth it, 2.1x'), texts.join(' | '));
	assert.ok(texts.includes('“Bounty on Garrick Padfoot”, back in Westfall, 900 yd · not worth it'), texts.join(' | '));
	assert.ok(texts.includes('“The Fargodeep Mine”, back in Elwynn Forest, 150 yd'), 'no verdict, none made up');
	for (const t of texts) assert.ok(!t.startsWith('Still to do'), t);
});

test('Standard: with other Along the way rows the heading does not say it, so each row does', () => {
	const out = run(`
ALONG = { { index = 1, title = "Wolves", goals = { { index = 1, step = 1, t = "kill", text = "Kill Plainstrider", status = "active", progress = { cur = 3, max = 7 }, map = 1429, x = 0.5, y = 0.5 } } } }
draw()
local along = GF.parts and GF.parts.along or T.GuideParts().along
emit({ label = along.Label:GetText(), rows = rows(along) })`);
	assert.notEqual(out.label, 'Still to do');
	const texts = out.rows.map((r) => r.text);
	assert.ok(texts.some((t) => t.startsWith('Still to do: “Wolves Across the Border”')), texts.join(' | '));
});

test('Atlas: the verdict is a line of its own under the quest, in its colour, and the row may hold three lines', () => {
	const out = run(`
T.SetLayout("atlas")
draw()
local along = T.GuideParts().along
local list = {}
for _, r in ipairs({ along:GetChildren() }) do
	if r:IsShown() and rawget(r, "Text") and (r.Text:GetText() or ""):find("Wolves") then list[#list + 1] = { raw = r.Text:GetText(), lines = r.Text:GetMaxLines(), shownLines = r.Text:GetNumLines() } end
end
emit(list)`, ['HopHopQuest', ATLAS]);
	assert.equal(out.length, 1, JSON.stringify(out));
	assert.match(out[0].raw, /^“Wolves Across the Border”\n\|c[0-9a-f]{8}worth it, 2\.1x\|r$/);
	assert.equal(out[0].lines, 3);
});

test('a row that says worth it keeps the word until the ratio falls well below the bar', () => {
	const out = run(`
local UI = HopHopQuest.UI
local function say(w, q) return (UI.StillVerdict(w, q)) end
emit({ up = say(1.55, 100), near = say(1.45, 100), low = say(1.2, 100), back = say(1.45, 100),
	other = say(1.45, 101), none = UI.StillVerdict(nil, 100) == nil })`);
	assert.equal(out.up, 'worth it, 1.6x', 'at the bar (1.5) or more: worth it');
	assert.equal(out.near, 'worth it, 1.4x', 'a little below the bar: the word holds');
	assert.equal(out.low, 'not worth it', 'well below: it goes');
	assert.equal(out.back, 'not worth it', 'and does not come back until the ratio reaches the bar again');
	assert.equal(out.other, 'not worth it', 'another quest holds nothing');
	assert.equal(out.none, true);
});
