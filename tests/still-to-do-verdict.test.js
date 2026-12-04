'use strict';
// A Still to do row (fork.worthIt): its verdict is short ("worth it, 2.1x" green, "not worth it" muted), one rule for both
// layouts (UI.StillVerdict). Standard: the heading says "Still to do", so the row does not (it does when the heading is "Along
// the way"); the verdict ends the row. Atlas: the verdict is a line of its own under the quest, and the row may be three
// lines, so it is never cut.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

const ATLAS = { name: 'Polestar_Skins', files: ['Skins/Atlas/Atlas.lua', 'Layouts/Atlas/Atlas.lua'] };

const SETUP = `
w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.moveTo(1429, 48, 42)
Polestar.RegisterPack({ addon = "Polestar_Test", id = "test", format = 1, title = "Test", author = "Test", version = "1", license = "MIT" })
Polestar.Set("behavior.suggestFrom", "test")
Polestar.RegisterGuide({ id = "test/still", pack = "test", title = "Still", minLevel = 1, maxLevel = 20,
	steps = { { goals = { { t = "goto", map = 1429, x = 0.40, y = 0.30, text = "Go to the hill" } } } } })
stub.login()
stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)
Polestar.Set("ui.shown", true)
local GF, E, T = Polestar.UI.GuideFrame, Polestar.Engine, Polestar.Theme
local ALONG = {}
E.GetAlong = function() return ALONG end
E.GetBehind = function()
	return {
		{ quest = 100, title = "Wolves Across the Border", zone = "Elwynn Forest", yards = 410, worth = 2.1, tripSecs = 180 },
		{ quest = 101, title = "Bounty on Garrick Padfoot", zone = "Westfall", yards = 900, worth = 0.6, tripSecs = 420 },
		{ quest = 102, title = "The Fargodeep Mine", zone = "Elwynn Forest", yards = 150 },
	}
end
Polestar.RoutePlan.Carried = function() return {} end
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

const run = (script, addons = ['Polestar']) => runAddon({ stubs: ['stub_world.lua'], addons, script: `${SETUP}\n${script}` }).emitted[0];

test('Standard: the heading says Still to do, so a row ends in a short verdict and does not say it again', () => {
	const out = run(`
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
emit(list)`, ['Polestar', ATLAS]);
	assert.equal(out.length, 1, JSON.stringify(out));
	assert.match(out[0].raw, /^“Wolves Across the Border”\n\|c[0-9a-f]{8}worth it, 2\.1x\|r$/);
	assert.equal(out[0].lines, 3);
});
