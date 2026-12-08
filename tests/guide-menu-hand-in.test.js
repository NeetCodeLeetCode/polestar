'use strict';
// The guide window's menu (UI/GuideFrameMenu.lua): "Hand in finished quests
// (N)" opens the shared hand-in guide for every ready quest.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

const script = (setup) => `
w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.moveTo(1429, 48, 42)
HopHopQuest.RegisterPack({ addon = "HopHopQuest_Test", id = "test", format = 1, title = "Test", author = "Test", version = "1", license = "MIT" })
HopHopQuest.Set("behavior.suggestFrom", "test")
HopHopQuest.Set("fork.menuGroups", false) -- the flat list: the folded menu keeps these rows under a header
HopHopQuest.RegisterGuide({ id = "test/menu", pack = "test", title = "Menu", minLevel = 1, maxLevel = 20,
	steps = { { goals = { { t = "accept", quest = 7, title = "Kobold Camp Cleanup", npc = 197, npcName = "Marshal McBride" } } } } })
stub.login()
stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)
HopHopQuest.Set("ui.shown", true)
local GF = HopHopQuest.UI.GuideFrame
GF.Layout(); stub.advance(1)
HopHopQuest.Engine.SetGuide(nil)
assert(not HopHopQuest.Engine.GetGuide() and #HopHopQuest.Engine.GetTabs() == 0, "the menu works without any selected or open guide")
${setup}
local W = HopHopQuest.Widgets
local got
local show = W.ShowMenu
W.ShowMenu = function(_, items, opts)
	assert(opts and opts.short, "the grouped menu keeps every action in view")
	got = items
end
GF.OpenMenu(CreateFrame("Button", nil, UIParent))
W.ShowMenu = show
local row, count = nil, 0
for _, it in ipairs(got or {}) do
	if it.icon == "icon-turnin" then row, count = it, count + 1 end
end
assert(count == 1, "the grouped menu has exactly one matching action")
if row and not row.disabled then row.onClick() end
emit({ text = row and row.text or false, disabled = row and row.disabled or false, guided = guided or false })`;

test('all ready quests: one counted row opens the shared hand-in guide without building a carried list; none, it says so', () => {
	const run = (list) => runAddon({ stubs: ['stub_world.lua'], addons: ['HopHopQuest'], script: script(`
		HopHopQuest.Handins.Ready = function() return ${list} end
		HopHopQuest.RoutePlan.Carried = function() error("opening the menu must not build recipient rows") end
		HopHopQuest.UI.GuideCarried = function() guided = "carried/log"; return "lookup/carried/log" end`) }).emitted[0];
	assert.deepEqual(run('{ 1, 2 }'), { text: 'Hand in finished quests (2)', disabled: false, guided: 'carried/log' });
	assert.deepEqual(run('{}'), { text: 'None to hand in', disabled: true, guided: false });
});

test('the quest log cleanup row is always there: with quests it opens the Quest room; none or no plan, it says the log is clean', () => {
	const run = (list) => runAddon({ stubs: ['stub_world.lua'], addons: ['HopHopQuest'], script: script(`
		HopHopQuest.RoutePlan.Unneeded = function() return ${list} end`).replace('it.icon == "icon-turnin"', 'it.icon == "cross"') }).emitted[0];
	assert.equal(run('{ { quest = 1 } }').text, 'Clean up quest log (1)');
	assert.deepEqual(run('{}'), { text: 'Quest log is clean', disabled: true, guided: false });
	assert.deepEqual(run('nil'), { text: 'Quest log is clean', disabled: true, guided: false });
});

test('no hand-in row in the guide window: two finished quests in the log, none in the step, and no line says so; the menu still offers them', () => {
	const out = runAddon({ stubs: ['stub_world.lua'], addons: ['HopHopQuest'], script: script(`
		HopHopQuest.Handins.Ready = function() return { 901, 902 } end
		HopHopQuest.UI.GuideCarried = function() guided = "carried/log"; return "lookup/carried/log" end
		HopHopQuest.Engine.SetGuide("test/menu")
		GF.Layout(); stub.advance(1)
		local shown = {}
		for _, l in ipairs(GF.lines) do
			if l:IsShown() then shown[#shown + 1] = l.Text:GetText() or "" end
		end
		emit({ shown = shown, gone = GF.HANDIN_ROW_MIN == nil and GF.handinClosed == nil and GF.DismissHandins == nil
			and HopHopQuest.GetDefault("guideWindow.handinRow") == nil })`) });
	const [window, menu] = out.emitted;
	assert.ok(window.gone, 'the row, its count and its close state are gone, and so is its setting');
	// An empty Lua table is emitted as {}, not []: the lines shown, as a list.
	const shown = Object.values(window.shown);
	assert.deepEqual(shown.filter((t) => /ready to hand in/i.test(t)), [], shown.join(' | '));
	assert.deepEqual(menu, { text: 'Hand in finished quests (2)', disabled: false, guided: 'carried/log' });
});
