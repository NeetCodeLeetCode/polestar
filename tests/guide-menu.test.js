'use strict';
// The guide window's menu (UI/GuideFrameMenu.lua, W.ShowMenu in
// Theme/Widgets.lua): the window's toggles as an icon bar on top, then the
// entries in groups, each after a separator, the guide reset alone at the
// foot; a row the header offers as a button is left out while that button
// shows. Against the real Core, Theme and UI and the fakes of
// tests/lua/stub_ui.lua.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { runAddon } = require('./helpers/lua');

const FILES = ['Core/Core.xml', 'Theme/Theme.xml', 'UI/UI.xml'];

// The menu is the flat list of groups unless `folds` asks for the fork's folded
// menu (UI/GuideMenuGroups.lua): the tests below the first block are of the
// list the maintainer's code builds.
function run(script, { folds = false } = {}) {
	return runAddon({
		stubs: ['stub_ui.lua'],
		addons: [{ name: 'HopHopQuest', files: FILES }],
		script: `uistub.install()\nstub.login()\nlocal GF, UI, W = HopHopQuest.UI.GuideFrame, HopHopQuest.UI, HopHopQuest.Widgets\n${folds ? '' : 'HopHopQuest.Set("fork.menuGroups", false)\n'}${script}`,
	}).emitted;
}

// The list the menu is given, as text: "[bar]", "-" for a separator, a row's
// text with "(colour,confirm)" after it when it has a colour of its own.
const MENU = `
local function menu()
	local got
	local show = W.ShowMenu
	W.ShowMenu = function(_, items, opts) got = { items = items, opts = opts } end
	GF.OpenMenu(GF.menuButton)
	W.ShowMenu = show
	local out, bar = {}, nil
	for _, it in ipairs(got.items) do
		if it.bar then
			bar = { caption = it.caption, color = it.captionColor or false, entries = {} }
			for _, e in ipairs(it.bar) do bar.entries[#bar.entries + 1] = { text = e.text, checked = e.checked == true } end
			out[#out + 1] = "[bar]"
		elseif it.separator then out[#out + 1] = "-"
		else
			out[#out + 1] = it.text
			if it.color then out[#out + 1] = "(" .. it.color .. (it.confirm and ",confirm" or "") .. ")" end
		end
	end
	return { items = out, bar = bar, short = got.opts and got.opts.short or false }
end
`;

const groupsOf = (items) => items.slice(2).join('|').split('|-|').map((g) => g.split('|'));
const BAR = ['Compact mode', 'Super compact', 'Transparent', 'Lock window', 'Pause'];

test('the guide menu: the window bar on top, then groups, the reset alone and in red, last, every row in view', () => {
	const [out] = run(`uistub.setGuide(uistub.elwynn, 3)\n${MENU}\nemit(menu())`);
	const { items, bar } = out;
	assert.equal(out.short, true, 'a menu of actions: no filter box past 12 rows');
	assert.equal(items[0], '[bar]');
	assert.equal(items[1], '-');
	assert.notEqual(items[items.length - 1], '-');
	for (let i = 1; i < items.length; i++) assert.ok(!(items[i] === '-' && items[i - 1] === '-'), `doubled separator: ${items}`);
	assert.deepEqual(bar.entries.map((e) => e.text), BAR);
	assert.ok(!bar.caption, 'no caption but under the pointer');
	for (const t of BAR) assert.ok(!items.includes(t), `${t} is in the bar, not a row`);
	const groups = groupsOf(items);
	const where = (t) => groups.findIndex((g) => g.includes(t));
	assert.equal(where('Choose guide'), 0);
	assert.equal(where('Open in new tab'), 0);
	assert.ok(where('Settings') > 0);
	if (where('Quick settings') !== -1) assert.equal(where('Quick settings'), where('Settings'));
	assert.deepEqual(groups[groups.length - 1], ['Reset from here', '(danger,confirm)', 'Reset everything', '(danger,confirm)'], 'the two resets stand alone, last, in the danger colour, asking twice');
	const key = (t) => t.toLowerCase();
	for (const g of groups.slice(0, -1)) {
		const rows = g.filter((t) => !t.startsWith('('));
		assert.deepEqual(rows, [...rows].sort((a, b) => (key(a) < key(b) ? -1 : key(a) > key(b) ? 1 : 0)), `each group A to Z: ${rows}`);
	}
});

test('rows the header shows as buttons stay out of the menu, and come back when those buttons are off', () => {
	const [shown, off] = run(`uistub.setGuide(uistub.elwynn, 3)\n${MENU}
		local nav = GF.menuButton:GetParent()
		nav.Skip:Show(); nav.Report:Show(); nav.Lookup:Show()
		emit(menu())
		nav.Skip:Hide(); nav.Report:Hide(); nav.Lookup:Hide()
		emit(menu())`);
	for (const t of ['Skip this step', 'Report a problem', 'Lookup']) {
		assert.ok(!shown.items.includes(t), `the header has ${t}: ${shown.items}`);
		assert.ok(off.items.includes(t), `${t} is back: ${off.items}`);
	}
	const groups = groupsOf(off.items);
	const where = (t) => groups.findIndex((g) => g.includes(t));
	assert.equal(where('Lookup'), 0, 'Lookup sits with Choose guide');
	assert.equal(where('Skip this step'), 1, 'the step with its Sync row, on their own');
	assert.equal(where('Report a problem'), where('Settings'));
});

test('super compact: the gear opens the menu, the header rows are back in it, and Compact mode switches it off', () => {
	const [out] = run(`uistub.setGuide(uistub.elwynn, 3)\n${MENU}
		local nav = GF.menuButton:GetParent()
		nav.Skip:Show(); nav.Lookup:Show()
		HopHopQuest.Set("ui.minimal", true)
		GF.Layout()
		local show, at, bar = W.ShowMenu, nil, nil
		W.ShowMenu = function(button, items) at, bar = button, items[1].bar end
		GF.mini.Menu:GetScript("OnClick")(GF.mini.Menu, "LeftButton")
		W.ShowMenu = show
		local m = menu()
		bar[1].onClick()
		emit({ m = m, anchor = at == GF.mini.Menu, minimal = HopHopQuest.Get("ui.minimal"), compact = HopHopQuest.Get("ui.compact"), nav = nav:IsShown() })`);
	assert.equal(out.anchor, true, 'the gear opens the menu at itself');
	for (const t of ['Skip this step', 'Lookup']) assert.ok(out.m.items.includes(t), `${t} is in the menu: ${out.m.items}`);
	const lit = Object.fromEntries(out.m.bar.entries.map((e) => [e.text, e.checked]));
	assert.deepEqual([lit['Compact mode'], lit['Super compact']], [false, true]);
	assert.deepEqual([out.minimal, out.compact, out.nav], [false, true, true], 'Compact mode leaves super compact for compact');
});

test('super compact: the open tabs just under the toggles, with one guide open too; Close tab and New tab are in their list', () => {
	const [out] = run(`uistub.setGuide(uistub.elwynn, 3)\n${MENU}
		HopHopQuest.Set("ui.minimal", true)
		GF.Layout()
		local m = menu()
		local got
		local show = W.ShowMenu
		W.ShowMenu = function(_, items) got = items end
		GF.OpenMenu(GF.menuButton)
		W.ShowMenu = show
		local list, close = {}, nil
		for _, it in ipairs(got[3].flyout()) do
			list[#list + 1] = it.separator and "-" or it.text
			if it.text == "Close tab" then close = it end
		end
		local before = #(GF.TabsOf(HopHopQuest.Engine) or {})
		if close and not close.disabled then close.onClick() end
		emit({ items = m.items, list = list, before = before, after = #(GF.TabsOf(HopHopQuest.Engine) or {}) })`);
	assert.match(out.items[2], /^Open tabs \(1\)/, `the tabs row first under the toggles: ${out.items}`);
	assert.equal(out.items[3], '-');
	assert.ok(!out.items.includes('Open in new tab'), 'New tab sits in the tabs list');
	const sep = out.list.indexOf('-');
	assert.deepEqual(out.list.slice(sep + 1, sep + 3), ['Close tab', 'Open in new tab'], `under the open tabs: ${out.list}`);
	assert.deepEqual([out.before, out.after], [1, 0], 'Close tab closes the tab in view (the strip, and its ×, hidden)');
});

test('a row with a flyout shows its list beside the menu on hover; another row hides it; its rows click and close the menu', () => {
	const [out] = run(`
		local anchor = CreateFrame("Frame", nil, UIParent)
		anchor:SetSize(100, 20)
		anchor:SetPoint("CENTER")
		local picked
		W.ShowMenu(anchor, {
			{ text = "Open tabs (2)", flyout = function() return { { text = "Elwynn", checked = true }, { separator = true }, { text = "Westfall", onClick = function() picked = "Westfall" end } } end },
			{ text = "Other" },
		}, { short = true })
		local rows = HopHopQuestMenu.rows
		stub.RunScript(rows[1], "OnEnter")
		local f = W.MenuFlyout()
		local texts = {}
		for _, r in ipairs(f and f.rows or {}) do if r:IsShown() then texts[#texts + 1] = r.Text:GetText() end end
		stub.RunScript(rows[1], "OnLeave")
		local kept = W.MenuFlyout() ~= nil
		stub.RunScript(rows[2], "OnEnter")
		local gone = W.MenuFlyout() == nil
		stub.RunScript(rows[1], "OnEnter")
		W.MenuFlyout().rows[2]:Click()
		emit({ texts = texts, kept = kept, gone = gone, picked = picked, menu = HopHopQuestMenu:IsShown(), fly = W.MenuFlyout() ~= nil })`);
	assert.deepEqual(out, { texts: ['Elwynn', 'Westfall'], kept: true, gone: true, picked: 'Westfall', menu: false, fly: false });
});

test('paused, the bar lights Pause and its caption says HopHopQuest is paused, in the warning colour', () => {
	const [{ bar }] = run(`uistub.setGuide(uistub.elwynn, 3)\n${MENU}\nHopHopQuest.TogglePaused()\nemit(menu())`);
	assert.deepEqual(bar.entries.find((e) => e.text === 'Pause'), { text: 'Pause', checked: true });
	assert.equal(bar.caption, 'HopHopQuest is paused');
	assert.equal(bar.color, 'warning');
});

test('a pin row wears a pin glyph that ships with the addon', () => {
	const [icon] = run(`
		local C, E = HopHopQuest.Compat, HopHopQuest.Engine
		C.IsOnQuest = function() return true end
		C.IsQuestReadyForTurnIn = function() return false end
		C.GetQuestTitle = function() return "Kobold Camp Cleanup" end
		E.PinQuest = E.PinQuest or function() end
		E.IsPinned = function() return false end
		local rows = GF.PinItems({ goals = { { quest = 7 } } })
		emit(rows[1] and rows[1].icon or false)`);
	assert.ok(icon, 'the step\'s quest has a pin row');
	const file = icon.replace(/^Interface\\AddOns\\HopHopQuest\\/, '').split('\\').join('/');
	assert.ok(fs.existsSync(path.join(__dirname, '..', 'addon', 'HopHopQuest', `${file}.tga`)), `${icon} is a texture in Media`);
});

test('a toggle bar: its buttons light while on, hovering one names it and its state in the caption, a click acts and closes', () => {
	const [out] = run(`
		local anchor = CreateFrame("Frame", nil, UIParent)
		anchor:SetSize(100, 20)
		anchor:SetPoint("CENTER")
		local clicked
		W.ShowMenu(anchor, {
			{ caption = "Window", bar = {
				{ text = "Compact mode", icon = "compact", checked = false, onClick = function() clicked = "compact" end },
				{ text = "Pause", icon = "pause", checked = true },
				{ text = "Hide window", icon = "close" },
			} },
			{ separator = true },
			{ text = "Options" },
		}, { short = true })
		local m = HopHopQuestMenu
		local bar = m.Bar
		local b = bar.buttons
		local function cap() return bar.Caption:GetText() end
		local rest = cap()
		stub.RunScript(b[1], "OnEnter"); local hoverOff = cap()
		stub.RunScript(b[1], "OnLeave"); local back = cap()
		stub.RunScript(b[2], "OnEnter"); local hoverOn = cap()
		stub.RunScript(b[2], "OnLeave")
		stub.RunScript(b[3], "OnEnter"); local hoverAction = cap()
		stub.RunScript(b[3], "OnLeave")
		local fits = b[1]:GetWidth() >= 30 and b[1]:GetWidth() * 3 + 12 <= m:GetWidth()
			and select(4, b[3]:GetPoint(1)) + b[3]:GetWidth() <= m:GetWidth() - 6
		local lit = { b[1].Lit:IsShown(), b[2].Lit:IsShown(), b[3].Lit:IsShown() }
		-- Below the bar (both hang from the menu's top): the row starts under it.
		local rowBelow = select(5, m.rows[1]:GetPoint(1)) <= select(5, bar:GetPoint(1)) - bar:GetHeight()
		b[1]:Click()
		local after = { clicked = clicked, open = m:IsShown() }
		-- A menu with no bar hides it.
		W.ShowMenu(anchor, { { text = "Close tab" } })
		local gone = not bar:IsShown()
		-- No caption of its own: no caption row, and a hover is a tooltip.
		W.ShowMenu(anchor, { { bar = { { text = "Pause", icon = "pause", checked = true } } }, { text = "Options" } }, { short = true })
		local plain = m.Bar
		local capH = bar:GetHeight()
		stub.RunScript(plain.buttons[1], "OnEnter")
		local tipText = GameTooltip.lines[1]
		stub.RunScript(plain.buttons[1], "OnLeave")
		W.ShowMenu(anchor, { { caption = "Window", bar = { { text = "Pause", icon = "pause", checked = true } } }, { text = "Options" } }, { short = true })
		local capH2 = m.Bar:GetHeight()
		emit({ plainH = capH, capH = capH2, tipText = tipText, rest = rest, hoverOff = hoverOff, back = back, hoverOn = hoverOn, hoverAction = hoverAction, lit = lit, fits = fits,
			rowBelow = rowBelow, after = after, gone = gone })`);
	assert.equal(out.tipText, 'Pause · On', 'with no caption, a hover is a tooltip');
	assert.equal(out.capH - out.plainH, 16, 'the caption row takes room only when there is a caption');
	assert.equal(out.rest, 'Window');
	assert.equal(out.hoverOff, 'Compact mode · Off');
	assert.equal(out.back, 'Window', 'off the button, the caption is back');
	assert.equal(out.hoverOn, 'Pause · On');
	assert.equal(out.hoverAction, 'Hide window', 'an action with no state has its name alone');
	assert.deepEqual(out.lit, [false, true, false], 'the one on is lit');
	assert.equal(out.fits, true, 'the buttons share the menu\'s width');
	assert.equal(out.rowBelow, true);
	assert.deepEqual(out.after, { clicked: 'compact', open: false });
	assert.equal(out.gone, true);
});

test('a short menu shows every row past 12, with no filter box', () => {
	const [out] = run(`
		local anchor = CreateFrame("Frame", nil, UIParent)
		anchor:SetSize(100, 20)
		anchor:SetPoint("CENTER")
		local items = {}
		for i = 1, 16 do items[i] = { text = "Row " .. i } end
		W.ShowMenu(anchor, items, { short = true })
		local shown = 0
		for _, r in ipairs(HopHopQuestMenu.rows) do if r:IsShown() then shown = shown + 1 end end
		local filter = rawget(HopHopQuestMenu, "Filter")
		emit({ shown = shown, filter = filter ~= nil and filter:IsShown() })`);
	assert.deepEqual(out, { shown: 16, filter: false });
});

test('Sync with my quests: a row in the step group, and a click syncs the guide and says so in the chat when nothing was marked', () => {
	const [out] = run(`uistub.setGuide(uistub.elwynn, 3)\n${MENU}
		local E = HopHopQuest.Engine
		local function row()
			local got
			local show = W.ShowMenu
			W.ShowMenu = function(_, items) got = items end
			GF.OpenMenu(GF.menuButton)
			W.ShowMenu = show
			for _, it in ipairs(got) do if it.text == "Sync with my quests" then return it end end
		end
		local calls, said = 0, {}
		-- The stub engine has no placement: the row asks for it.
		E.SyncPlacement = function() calls = calls + 1; return "Already in sync.", false end
		local shown = menu().items
		local r = row()
		HopHopQuest.Print = function(m) said[#said + 1] = m end
		r.onClick()
		local first = { calls = calls, said = said[1] or false }
		E.SyncPlacement = function() calls = calls + 1; return "Placed you at step 4: 2 steps marked done.", true end
		r.onClick()
		emit({ shown = shown, enabled = r.disabled ~= true, tip = r.tip ~= nil, first = first, calls = calls, saidAfterMarked = #said })`);
	const groups = groupsOf(out.shown);
	const where = (t) => groups.findIndex((g) => g.includes(t));
	assert.equal(where('Sync with my quests'), 1, 'it sits in the step group, after the guide and tabs');
	assert.equal(out.enabled, true);
	assert.equal(out.tip, true, 'the row says what it does');
	assert.deepEqual(out.first, { calls: 1, said: 'Already in sync.' }, 'nothing marked: the chat says so');
	assert.equal(out.calls, 2);
	assert.equal(out.saidAfterMarked, 1, 'something marked: the window\'s banner says it, not the chat');
});

test('Recalibrate the arrow: a row next to Sync with my quests, and a click recalibrates and says so in the chat', () => {
	const [out] = run(`uistub.setGuide(uistub.elwynn, 3)\n${MENU}
		local E = HopHopQuest.Engine
		local function row()
			local got
			local show = W.ShowMenu
			W.ShowMenu = function(_, items) got = items end
			GF.OpenMenu(GF.menuButton)
			W.ShowMenu = show
			for _, it in ipairs(got) do if it.text == "Recalibrate the arrow" then return it end end
		end
		local calls, said = 0, {}
		E.Recalibrate = function() calls = calls + 1; return "Recalibrated." end
		local shown = menu().items
		local r = row()
		HopHopQuest.Print = function(m) said[#said + 1] = m end
		r.onClick()
		emit({ shown = shown, enabled = r.disabled ~= true, tip = r.tip ~= nil, calls = calls, said = said[1] or false })`);
	const groups = groupsOf(out.shown);
	const where = (t) => groups.findIndex((g) => g.includes(t));
	assert.equal(where('Recalibrate the arrow'), where('Sync with my quests'), 'it sits in the step group, with Sync');
	assert.equal(out.enabled, true);
	assert.equal(out.tip, true, 'the row says what it does');
	assert.equal(out.calls, 1);
	assert.equal(out.said, 'Recalibrated.', 'the chat says what it did');
});

test('the short menu: the rows used while questing stay in view, the rest sits on one More page', () => {
	const [out] = run(`uistub.setGuide(uistub.elwynn, 3)\n${MENU}\nemit(menu())`, { folds: true });
	const { items } = out;
	assert.equal(items[0], '[bar]');
	assert.notEqual(items[items.length - 1], '-');
	for (let i = 1; i < items.length; i++) assert.ok(!(items[i] === '-' && items[i - 1] === '-'), `doubled separator: ${items}`);
	for (const t of ['Choose guide', 'Open in new tab', 'Sync with my quests', 'Recalibrate the arrow', 'Quick settings', 'Settings']) assert.ok(items.includes(t), `${t} stays in view: ${items}`);
	for (const t of ['Reset window size', 'Copy routing report', 'Clear routing report', 'Reset from here', 'Reset everything']) {
		assert.ok(!items.includes(t), `${t} is on the More page: ${items}`);
	}
	assert.ok(!items.includes('None to hand in'), 'no greyed row for a hand-in that is not there');
	assert.equal(items[items.length - 1], 'More', 'More is the last row');
	const rows = items.filter((t) => t !== '-' && t !== '[bar]' && !t.startsWith('('));
	assert.ok(rows.length <= 12, `the first level holds at most 12 rows: ${rows}`);
});

test('More opens a page: Back first, groups apart, the extras before the resets, the resets last and in red', () => {
	const [out] = run(`uistub.setGuide(uistub.elwynn, 3)\n${MENU}
		local shown = W.ShowMenu
		local last, calls = nil, 0
		W.ShowMenu = function(_, items) last = items calls = calls + 1 end
		GF.OpenMenu(GF.menuButton)
		local first = last
		local function find(items, text) for _, it in ipairs(items) do if it.text == text then return it end end end
		find(first, "More").onClick()
		local page = last
		local function names(items) local t = {} for _, it in ipairs(items) do t[#t + 1] = it.text or "-" if it.color then t[#t + 1] = "(" .. it.color .. ")" end end return t end
		local pageNames = names(page)
		find(page, "Back").onClick()
		W.ShowMenu = shown
		emit({ page = pageNames, back = names(last), first = names(first), calls = calls })`, { folds: true });
	const p = out.page;
	assert.equal(p[0], 'Back');
	assert.equal(p[1], '-');
	for (let i = 1; i < p.length; i++) assert.ok(!(p[i] === '-' && p[i - 1] === '-'), `doubled separator: ${p}`);
	assert.notEqual(p[p.length - 1], '-');
	// The quest log rows show only with something to do and Reset window size only once the size changed (upstream 0.4.5).
	for (const t of ['Copy routing report', 'Clear routing report', 'Reset from here', 'Reset everything']) {
		assert.ok(p.includes(t), `${t} is on the page: ${p}`);
	}
	const at = (t) => p.indexOf(t);
	assert.ok(at('Copy routing report') < at('Clear routing report'), 'the extras follow the tools');
	assert.ok(at('Clear routing report') < at('Reset from here'), 'the resets come last');
	assert.deepEqual(p.slice(-4), ['Reset from here', '(danger)', 'Reset everything', '(danger)']);
	assert.equal(p[p.indexOf('Reset from here') - 1], '-', 'the resets stand apart');
	assert.equal(p[p.indexOf('Clear routing report') + 1], '(danger)', 'the destructive row of a group is last in it');
	assert.deepEqual(out.back, out.first, 'Back draws the first level again');
});

test('with the fold switch off the menu is the flat list', () => {
	const [out] = run(`uistub.setGuide(uistub.elwynn, 3)\n${MENU}\nemit(menu())`);
	assert.ok(out.items.includes('Recalibrate the arrow') && out.items.includes('Reset everything'));
	assert.ok(!out.items.includes('More'));
});

// Ported from upstream 0.4.5 (the merge took ours where these conflicted).
test('a keepOpen row (Free mode\'s order) runs and leaves the menu open, relabelled; another row still closes it', () => {
	const [out] = run(`
		local anchor = CreateFrame("Frame", nil, UIParent)
		anchor:SetSize(100, 20)
		anchor:SetPoint("CENTER")
		local order = { text = "Order: balanced", tip = "Balanced", keepOpen = true }
		order.onClick = function(it) it.text, it.tip = "Order: nearest first", "Nearest" end
		local other = false
		W.ShowMenu(anchor, { order, { text = "Other", onClick = function() other = true end } }, { short = true })
		HopHopQuestMenu.rows[1]:Click()
		local kept = { HopHopQuestMenu:IsShown(), HopHopQuestMenu.rows[1].Text:GetText() }
		HopHopQuestMenu.rows[2]:Click()
		emit({ kept = kept, closed = not HopHopQuestMenu:IsShown(), other = other })`);
	assert.deepEqual(out, { kept: [true, 'Order: nearest first'], closed: true, other: true });
});
