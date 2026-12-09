'use strict';
// A step note the guide window folds to one line (UI/GuideFrameLayout.lua foldNote) shows its whole text on
// hover while fork.noteHover is on, and says a click keeps it open. A whole note, an open one and the switch off
// show nothing.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

const LONG = 'Shimmering Flats: kill these as you move along the road and loot the crates for the Gnome engineers who wait at the lift';
const SCRIPT = `
w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.moveTo(1429, 48, 42)
HopHopQuest.RegisterPack({ addon = "HopHopQuest_Test", id = "test", format = 1, title = "Test", author = "Test", version = "1", license = "MIT" })
HopHopQuest.Set("behavior.suggestFrom", "test")
HopHopQuest.RegisterGuide({ id = "test/note", pack = "test", title = "Note", minLevel = 1, maxLevel = 20,
	steps = {
		{ note = "${LONG}", goals = { { t = "accept", quest = 7, title = "Kobold Camp Cleanup", npc = 197, npcName = "Marshal McBride" } } },
		{ note = "Short.", goals = { { t = "accept", quest = 8, title = "Eagan Peltskinner", npc = 196, npcName = "Eagan Peltskinner" } } },
	} })
stub.login()
stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)
HopHopQuest.Set("ui.shown", true)
local GF = HopHopQuest.UI.GuideFrame
local F = _G.HopHopQuestGuideFrame
local function draw() GF.Layout(); if GF.Render then GF.Render() end; stub.advance(1) end
local function seen()
	GameTooltip:Hide()
	local tip = GF.parts.tip
	stub.RunScript(tip, "OnEnter")
	local shown = GameTooltip:IsShown() and GameTooltip:GetOwner() == tip
	local texts = {}
	for _, l in ipairs(GameTooltip.lines or {}) do texts[#texts + 1] = l end
	stub.RunScript(tip, "OnLeave")
	return { shown = shown, texts = texts }
end
`;

function run(body) {
	return runAddon({ stubs: ['stub_world.lua'], addons: ['HopHopQuest'], script: `${SCRIPT}\n${body}` }).emitted;
}

test('a cut note shows whole on hover with the click line', () => {
	const [out] = run(`
draw()
draw()
emit(seen())`);
	assert.equal(out.shown, true, JSON.stringify(out));
	assert.ok(out.texts.join(' ').includes('loot the crates for the Gnome engineers'), JSON.stringify(out));
	assert.ok(out.texts.some((t) => /keep it open/i.test(t)), JSON.stringify(out));
});

test('a whole note, an open note and the switch off show no tooltip', () => {
	const out = run(`
GF.GoToStep = nil
draw()
local cutOn = seen()
HopHopQuest.Set("fork.noteHover", false)
local off = seen()
HopHopQuest.Set("fork.noteHover", true)
GF.parts.tip:Click(); draw()
local open = seen()
GF.parts.tip:Click(); draw()
HopHopQuest.Engine.Goto(2); draw()
local short = seen()
emit({ cutOn = cutOn, off = off, open = open, short = short })`)[0];
	assert.equal(out.cutOn.shown, true, JSON.stringify(out));
	assert.equal(out.off.shown, false, 'the switch off: no tooltip');
	assert.equal(out.open.shown, false, 'an open note: no tooltip');
	assert.equal(out.short.shown, false, 'a note that fits: no tooltip');
});
