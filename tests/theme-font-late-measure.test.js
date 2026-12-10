'use strict';
// The guide window sometimes drew a step half: a goal row too short for its text, the text running under the next
// row. At a first login a face shipped in an addon's folder (Aurora's Inter) loads only after the loading screen;
// a string measured before that measures as blank, one line and no width. #4560 and #5293 set such strings' text
// again once the face loads, but the rows measured meanwhile kept their one-line height. Here a face measures blank
// until a frame after the loading screen has gone: once it has gone, every row of the guide window is as tall as a
// fresh render makes it, with nothing else happening (no step update, no tab switch).
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

test('a guide window laid out before its addon face loaded is measured again once the face has loaded', () => {
	const [out] = runAddon({
		stubs: ['stub_world.lua', 'stub_ui.lua'],
		saved: { HopHopQuest: 'HopHopQuestDB = { settings = { ui = { skin = "aurora", shown = true } } }' },
		addons: ['HopHopQuest', 'HopHopQuest_Skins'],
		script: `
local M = stub.Methods
local gone -- when the loading screen went
-- A string in an addon's face measures blank (one line, no width) until a frame after the loading screen went.
local function blank(fs)
	local path = fs.font and fs.font[1]
	return type(path) == "string" and path:find("^Interface\\\\AddOns\\\\") ~= nil and not (gone and stub.now > gone)
end
local height, width, unbounded = M.GetStringHeight, M.GetStringWidth, M.GetUnboundedStringWidth
M.GetStringHeight = function(self) if blank(self) then return (self.font and self.font[2]) or 12 end return height(self) end
M.GetStringWidth = function(self) if blank(self) then return 0 end return width(self) end
M.GetUnboundedStringWidth = function(self) if blank(self) then return 0 end return unbounded(self) end
uistub.install()
stub.fire("PLAYER_LOGIN")
stub.fire("PLAYER_ENTERING_WORLD", true, false)
uistub.openTabs({ { uistub.elwynn, 3 } }, 1)
stub.advance(0.1)
local F = HopHopQuestGuideFrame
-- Each shown string of the window with the height of the region that holds it.
local function rows()
	local out = {}
	local function walk(f)
		for _, r in ipairs(f.regions or {}) do
			if r.kind == "FontString" and r.text and r.text ~= "" and M.IsVisible(r) then
				out[#out + 1] = { text = r.text, height = math.floor(r:GetParent():GetHeight() + 0.5) }
			end
		end
		for _, c in ipairs(f.children or {}) do walk(c) end
	end
	walk(F)
	return out
end
local early = rows()
gone = stub.now
stub.fire("LOADING_SCREEN_DISABLED")
stub.advance(0.1)
stub.advance(1.5)
local settled = rows()
HopHopQuest.UI.GuideFrame.Render()
emit({ shown = F:IsShown(), early = early, settled = settled, fresh = rows() })`,
	}).emitted;
	assert.ok(out.shown, 'the guide window shows');
	const grew = out.fresh.filter((r, i) => out.early[i] && out.early[i].text === r.text && r.height > out.early[i].height);
	assert.ok(grew.length > 0, 'a row measured behind the loading screen was too short (the case under test)');
	assert.deepEqual(out.settled, out.fresh, 'once the face has loaded every row is as tall as a fresh render makes it');
});

// The user's report of 2026-12-10, after a game restart: the guide window's Journey rows showed their pins and
// times, but no names or numbers, for minutes, until a /reload. The face was not loaded a second after the loading
// screen, and rows made after that took it without a wait. Here the face loads 5 s after the loading screen: a
// string that took it behind the loading screen, and one that took it 2 s after, both draw once it has loaded.
test('strings in an addon face draw once the face loads, however late, whenever they took it', () => {
	const [out] = runAddon({
		stubs: ['stub_world.lua'],
		addons: ['HopHopQuest'],
		script: `
local T = HopHopQuest.Theme
local gone
local drawn = {}
local function loaded() return gone ~= nil and stub.now >= gone + 5 end
local function make(text)
	local fs = UIParent:CreateFontString()
	local setText = fs.SetText
	fs.SetText = function(self, t, ...)
		setText(self, t, ...)
		drawn[self] = loaded() and t or ""
	end
	T.SetFace(fs, "Interface\\\\AddOns\\\\HopHopQuest\\\\Media\\\\Fonts\\\\Inter-Medium.ttf", 12, "")
	fs:SetText(text)
	return fs
end
stub.fire("PLAYER_LOGIN")
stub.fire("PLAYER_ENTERING_WORLD", true, false)
local early = make("Walk to the lift")
gone = stub.now
stub.fire("LOADING_SCREEN_DISABLED")
stub.advance(2)
local late = make("Follow the path out")
local blank = { drawn[early], drawn[late] }
for _ = 1, 40 do stub.advance(1) end
emit({ blank = blank, drawn = { drawn[early], drawn[late] } })`,
	}).emitted;
	assert.deepEqual(out.blank, ['', ''], 'before the face loaded both stood blank');
	assert.deepEqual(out.drawn, ['Walk to the lift', 'Follow the path out'], 'once it loaded both drew');
});

// A string in a hidden window is not set again at each pass (hundreds of them made garbage for nothing). It is
// marked, and drawn the next time its text is set, even to the same text, as a window does when it shows.
test('a string hidden while its face loaded draws once its window sets its text on show', () => {
	const [out] = runAddon({
		stubs: ['stub_world.lua'],
		addons: ['HopHopQuest'],
		script: `
local T = HopHopQuest.Theme
local gone
local drawn, sets = {}, 0
local function loaded() return gone ~= nil and stub.now >= gone + 5 end
local window = CreateFrame("Frame", nil, UIParent)
window:Hide()
local fs = window:CreateFontString()
local setText = fs.SetText
fs.SetText = function(self, t, ...)
	sets = sets + 1
	setText(self, t, ...)
	drawn[self] = loaded() and t or ""
end
HopHopQuest.Set("ui.font", "inter")
T.Font(fs, "body")
fs:SetText("Walk to the zeppelin tower")
stub.fire("PLAYER_LOGIN")
stub.fire("PLAYER_ENTERING_WORLD", true, false)
gone = stub.now
stub.fire("LOADING_SCREEN_DISABLED")
for _ = 1, 40 do stub.advance(1) end
local hiddenSets, hidden = sets, drawn[fs]
window:Show()
fs:SetText("Walk to the zeppelin tower")
emit({ face = (fs:GetFont()), hiddenSets = hiddenSets, hidden = hidden, shown = drawn[fs] })`,
	}).emitted;
	assert.match(out.face, /^Interface\\AddOns\\/, 'the string draws in an addon face');
	assert.equal(out.hidden, '', 'hidden, it was not set again by the passes and stood blank');
	assert.equal(out.shown, 'Walk to the zeppelin tower', 'set to the same text on show, it draws');
});

// One door: a string takes a font through Theme.SetFace (or Theme.Font, which uses it), so a string in an addon's
// face is one the passes above set again. A bare :SetFont( in the addon's Lua fails here until it goes through
// Theme.SetFace or is listed in KNOWN with its reason. Translation addons and bundled libraries are not scanned.
const KNOWN = {
	'HopHopQuest/Theme/Theme.lua': 'the door itself: Theme.SetFace, its game-font fallback and an edit box\'s own font object',
	'HopHopQuest/Nav/Nav.lua': 'the game font (STANDARD_TEXT_FONT), always loaded',
	'HopHopQuest/Nav/Pins.lua': 'the game font (STANDARD_TEXT_FONT), always loaded',
	'HopHopQuest/Nav/Arrow.lua': 'only where the Theme is missing, in the game font',
	'HopHopQuest/UI/GameMenu.lua': "copies the game menu's own button font onto the mirror button, never an addon face of ours",
};
test('every font set in the addon goes through Theme.SetFace', () => {
	const fsMod = require('node:fs');
	const pathMod = require('node:path');
	const { ROOT } = require('./helpers/lua');
	const base = pathMod.join(ROOT, 'addon');
	const LOCALE = /^HopHopQuest_(deDE|esES|esMX|frFR|koKR|ptBR|ruRU|trTR|zhCN|zhTW)$/;
	const found = [];
	const walk = (dir) => {
		for (const e of fsMod.readdirSync(dir, { withFileTypes: true })) {
			const p = pathMod.join(dir, e.name);
			if (e.isDirectory()) {
				if (e.name === 'Libs' || (dir === base && LOCALE.test(e.name))) continue;
				walk(p);
			} else if (e.name.endsWith('.lua')) {
				const rel = pathMod.relative(base, p).split(pathMod.sep).join('/');
				if (KNOWN[rel]) continue;
				fsMod.readFileSync(p, 'utf8').split('\n').forEach((line, i) => {
					if (/:SetFont\(/.test(line.replace(/--.*$/, ''))) found.push(`${rel}:${i + 1}: ${line.trim()}`);
				});
			}
		}
	};
	walk(base);
	assert.deepEqual(found, [], 'a bare :SetFont( outside Theme.SetFace');
	for (const rel of Object.keys(KNOWN)) assert.ok(fsMod.existsSync(pathMod.join(base, rel)), `KNOWN lists ${rel}, which is gone`);
});
