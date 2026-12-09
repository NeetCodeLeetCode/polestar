'use strict';
// Moving the guide window (fork.dragAnywhere, GF.DragZone in UI/GuideFrameWindow.lua): a press and drag on
// a tab or on the blank of the window moves it, a tab's plain click still switches to it, a locked window
// says it is locked, and the switch off leaves only the bars and the foot. Against the real Core, Theme and
// UI and the fakes of tests/lua/stub_ui.lua.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

const FILES = ['Core/Core.xml', 'Theme/Theme.xml', 'UI/UI.xml'];

function run(script) {
	return runAddon({
		stubs: ['stub_ui.lua'],
		addons: [{ name: 'HopHopQuest', files: FILES }],
		script: `uistub.install()\nstub.login()\nlocal GF = HopHopQuest.UI.GuideFrame
local F = HopHopQuestGuideFrame
uistub.openTabs({ { uistub.elwynn, 3 }, { uistub.tailoring, 2 } }, 1)
GF.Layout()
-- A drag (HopHopQuest.DragWindow): the press at the first point, the pointer's travel, the release.
local function drag(part, dx, dy)
	-- The stub lays a window out by its x and y, not its anchors: stand it, press, and read where the drag anchored it.
	F.x, F.y = 300, 400
	F:ClearAllPoints()
	F:SetPoint("TOPLEFT", UIParent, "BOTTOMLEFT", F.x, F.y + F:GetHeight())
	local left0, top0 = F:GetLeft(), F:GetTop()
	stub.cursor = { 900, 500 }
	stub.RunScript(part, "OnMouseDown", "LeftButton")
	stub.cursor = { 900 + dx, 500 + dy }
	stub.advance(0.05)
	local _, _, _, left, top = F:GetPoint(1)
	stub.RunScript(part, "OnMouseUp", "LeftButton")
	if left == left0 and top == top0 then return 0, 0 end
	return left - left0, top - top0
end
${script}`,
	}).emitted;
}

test('the blank of the window moves it, and the switch off leaves it where it is', () => {
	const [out] = run(`
		local on = { drag(F, 40, -25) }
		HopHopQuest.Set("fork.dragAnywhere", false)
		local off = { drag(F, 40, -25) }
		emit({ on = on, off = off })`);
	assert.deepEqual(out.on, [40, -25], 'moves with the pointer');
	assert.deepEqual(out.off, [0, 0], 'switch off: a press on the blank does nothing');
});

test('a tab moves the window when dragged and switches to the guide when only clicked', () => {
	const [out] = run(`
		local tab = GF.tabs[2]
		uistub.calls = {}
		local dx, dy = drag(tab, 30, 15)
		local afterDrag = #uistub.calls
		stub.RunScript(tab, "OnClick", "LeftButton")
		local afterDragClick = #uistub.calls
		-- A plain click: a press and a release with no travel.
		stub.cursor = { 700, 400 }
		stub.RunScript(tab, "OnMouseDown", "LeftButton")
		stub.RunScript(tab, "OnMouseUp", "LeftButton")
		stub.RunScript(tab, "OnClick", "LeftButton")
		local selects = 0
		for _, c in ipairs(uistub.calls) do if c[1] == "SelectTab" then selects = selects + 1 end end
		emit({ dx = dx, dy = dy, afterDrag = afterDrag, afterDragClick = afterDragClick, selects = selects })`);
	assert.deepEqual([out.dx, out.dy], [30, 15], 'the tab drags the window');
	assert.equal(out.afterDragClick, out.afterDrag, 'the click that ends a drag switches nothing');
	assert.equal(out.selects, 1, 'a plain click switches to the tab once');
});

test('a tab still switches on a click with the switch off, and does not move the window', () => {
	const [out] = run(`
		HopHopQuest.Set("fork.dragAnywhere", false)
		local tab = GF.tabs[2]
		local dx, dy = drag(tab, 30, 15)
		uistub.calls = {}
		stub.RunScript(tab, "OnClick", "LeftButton")
		emit({ dx = dx, dy = dy, selects = #uistub.calls })`);
	assert.deepEqual([out.dx, out.dy], [0, 0]);
	assert.equal(out.selects, 1);
});

test('a right click after a drag still opens the tab menu', () => {
	const [out] = run(`
		local tab = GF.tabs[1]
		drag(tab, 30, 15)
		local opened = false
		local show = HopHopQuest.Widgets.ShowMenu
		HopHopQuest.Widgets.ShowMenu = function() opened = true end
		stub.RunScript(tab, "OnClick", "RightButton")
		HopHopQuest.Widgets.ShowMenu = show
		emit({ opened = opened })`);
	assert.equal(out.opened, true);
});

test('a locked window stays put and says why when a drag is tried, from the bars and the blank alike', () => {
	const [out] = run(`
		HopHopQuest.Set("ui.locked", true)
		local nav, tab = GF.parts.nav, GF.tabs[1]
		local moved = { (drag(F, 40, -25)), (drag(nav, 40, -25)), (drag(tab, 40, -25)) }
		-- The press alone says nothing; the pointer moving with the button held does.
		GameTooltip:Hide(); GameTooltip:ClearLines()
		stub.cursor = { 900, 500 }
		stub.RunScript(F, "OnMouseDown", "LeftButton")
		stub.advance(0.05)
		local pressOnly = #GameTooltip.lines
		stub.cursor = { 920, 505 }
		stub.advance(0.05)
		local tip = GameTooltip.lines[1] or ""
		local owner = GameTooltip.owner == F
		stub.RunScript(F, "OnMouseUp", "LeftButton")
		stub.advance(3)
		emit({ moved = moved, pressOnly = pressOnly, tip = tip, owner = owner, gone = not GameTooltip:IsShown() })`);
	assert.ok(out.moved.every((m) => m === 0), 'no part moves a locked window');
	assert.equal(out.pressOnly, 0, 'a press that does not move says nothing');
	assert.match(out.tip, /locked/i, 'the tooltip says it is locked');
	assert.equal(out.owner, true);
	assert.equal(out.gone, true, 'it goes after a moment');
});

test('a plain click on a tab of a locked window switches to it and shows no lock tooltip', () => {
	const [out] = run(`
		HopHopQuest.Set("ui.locked", true)
		local tab = GF.tabs[2]
		GameTooltip:Hide(); GameTooltip:ClearLines()
		stub.cursor = { 700, 400 }
		stub.RunScript(tab, "OnMouseDown", "LeftButton")
		-- Hand jitter of a pixel or two is still a click.
		stub.cursor = { 701, 401 }
		stub.advance(0.05)
		stub.RunScript(tab, "OnMouseUp", "LeftButton")
		uistub.calls = {}
		stub.RunScript(tab, "OnClick", "LeftButton")
		stub.advance(0.05)
		emit({ lines = #GameTooltip.lines, switched = #uistub.calls > 0 })`);
	assert.equal(out.lines, 0, 'no lock tooltip on a click');
	assert.equal(out.switched, true, 'the click still switches');
});

test('with the switch off a locked window says nothing', () => {
	const [out] = run(`
		HopHopQuest.Set("ui.locked", true)
		HopHopQuest.Set("fork.dragAnywhere", false)
		stub.cursor = { 900, 500 }
		stub.RunScript(GF.parts.nav, "OnMouseDown", "LeftButton")
		stub.cursor = { 930, 520 }
		stub.advance(0.05)
		emit({ lines = #GameTooltip.lines })`);
	assert.equal(out.lines, 0);
});

test('the XP pace row moves the window when dragged, and the switch off leaves it', () => {
	const [out] = run(`
		local on = { drag(GF.xp, 30, -10) }
		HopHopQuest.Set("fork.dragAnywhere", false)
		local off = { drag(GF.xp, 30, -10) }
		emit({ on = on, off = off, mouse = GF.xp:IsMouseEnabled() })`);
	assert.deepEqual(out.on, [30, -10]);
	assert.deepEqual(out.off, [0, 0]);
	assert.equal(out.mouse, true, 'its tooltip keeps the pointer');
});

test('the step number tells what its click and its wheel do', () => {
	const [out] = run(`
		local hit = GF.parts.nav.Steps.Hit
		GameTooltip:Hide(); GameTooltip:ClearLines()
		stub.RunScript(hit, "OnEnter")
		emit({ lines = GameTooltip.lines })`);
	const text = JSON.stringify(out.lines);
	assert.match(text, /Click to browse the steps/);
	assert.match(text, /Scroll/);
});
