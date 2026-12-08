'use strict';
// A face without a glyph draws a box. The enUS game font has no arrow: the On the way heading read "ON THE WAY · [box]
// WITCHWING TALON" (client 1.60.1). One rule for the whole addon, as for "·" (tests/separator-glyph.test.js):
//   - Theme.Arrow(face) / Theme.GlyphText(text, face): "→" and "↔" only in a face that has them (the bundled Inter and
//     Fira Sans; the list is read from their cmaps here), "->" and "<->" in any other face, the game's included.
//   - A Theme.Font string takes it on every SetText, whoever set the text (a join, a translation, a guide text); an edit
//     box is left alone, its text is the player's or one they copy.
//   - No Lua source of the addon spells a symbol outside the game font's set (a literal or a "\226\134\146" escape), so a
//     new arrow, tick or sign fails here until it goes through a rule above or is listed in KNOWN with its reason.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { Font } = require('../tools/preview/font');
const { runAddon, ROOT } = require('./helpers/lua');

const ADDON = path.join(ROOT, 'addon');
const ARROW = '→';
const BOTH = '↔';
const GAME = 'Fonts\\\\FRIZQT__.TTF';
const FIRA = 'Interface\\\\AddOns\\\\HopHopQuest\\\\Media\\\\Fonts\\\\FiraSans-Medium.ttf';
const INTER = 'Interface\\\\AddOns\\\\HopHopQuest\\\\Media\\\\Fonts\\\\Inter-Medium.ttf';

const lua = (script) => runAddon({ stubs: ['stub_world.lua'], addons: ['HopHopQuest'], login: true, script }).emitted;

function bundledFonts() {
	const out = [];
	const walk = (dir) => {
		for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
			if (e.name === 'Libs') continue;
			const p = path.join(dir, e.name);
			if (e.isDirectory()) walk(p);
			else if (/\.(ttf|otf)$/i.test(e.name)) out.push(p);
		}
	};
	walk(ADDON);
	return out;
}

test('Theme.Arrow: "→" in Inter and Fira Sans, "->" in the game font, an unknown face and with no face named', () => {
	const [r] = lua(`local T = HopHopQuest.Theme
emit({
	game = T.Arrow("${GAME}"), fira = T.Arrow("${FIRA}"), inter = T.Arrow("${INTER}"),
	cyr = T.Arrow("Fonts\\\\FRIZQT___CYR.TTF"), other = T.Arrow("Interface\\\\AddOns\\\\EllesmereUI\\\\media\\\\fonts\\\\Expressway.ttf"),
	text = T.GlyphText("a ${ARROW} b ${BOTH} c", "${FIRA}"), both = T.GlyphText("a ${ARROW} b ${BOTH} c", "${INTER}"),
	game2 = T.GlyphText("a ${ARROW} b ${BOTH} c", "${GAME}"), plain = T.GlyphText("no arrow here", "${GAME}"),
})`);
	assert.deepEqual(r, {
		game: '->', fira: ARROW, inter: ARROW, cyr: '->', other: '->',
		text: `a ${ARROW} b <-> c`, both: `a ${ARROW} b ${BOTH} c`, game2: 'a -> b <-> c', plain: 'no arrow here',
	});
});

test('the faces Theme lists have the glyph, and no other bundled face has it (read from each cmap)', () => {
	const fonts = bundledFonts();
	assert.ok(fonts.length >= 11, `bundled fonts found: ${fonts.length}`);
	const [listed] = lua(`local out = {}
for _, g in ipairs(HopHopQuest.Theme.GLYPHS) do local t = {}; for k in pairs(g.has) do t[#t + 1] = k end; table.sort(t); out[#out + 1] = { char = g.char, faces = t } end
emit(out)`);
	assert.equal(listed.length, 4);
	for (const g of listed) {
		const cp = g.char.codePointAt(0);
		for (const f of fonts) {
			const name = path.basename(f).toLowerCase();
			const has = new Font(f).glyphId(cp) > 0;
			assert.equal(g.faces.includes(name), has, `${path.relative(ROOT, f)} ${has ? 'has' : 'lacks'} U+${cp.toString(16)} but Theme says the opposite`);
		}
	}
});

// A HopHopQuest string (Theme.Font) and an edit box, each drawn in a face, set to a text with arrows.
const STRINGS = (face) => `local fs = UIParent:CreateFontString(nil, "OVERLAY")
HopHopQuest.Theme.Font(fs, "small")
fs:SetFont("${face}", 12)
fs:SetText("A ${ARROW} B")
local a = fs:GetText()
fs:SetFormattedText("%s  \\194\\183  %s", "C ${BOTH} D", "E ${ARROW} F")
emit({ one = a, two = fs:GetText() })`;

test('a Theme.Font string drawn in a face without the arrow shows the ASCII form, whoever set the text', () => {
	const [game] = lua(`HopHopQuest.Set("ui.font", "game")\n${STRINGS(GAME)}`);
	assert.equal(game.one, 'A -> B');
	assert.equal(game.two, 'C <-> D  ·  E -> F');
	const [fira] = lua(STRINGS(FIRA));
	assert.equal(fira.one, `A ${ARROW} B`, 'a face with the arrow keeps it');
	assert.equal(fira.two, `C <-> D  ·  E ${ARROW} F`, 'Fira Sans has "→" but not "↔"');
});

test('an edit box keeps the text it was given, arrows and all (the player\'s, or one they copy)', () => {
	const [r] = lua(`local eb = CreateFrame("EditBox", nil, UIParent)
HopHopQuest.Theme.Font(eb, "body")
eb:SetFont("${GAME}", 12)
eb:SetText("A ${ARROW} B")
emit({ text = eb:GetText() })`);
	assert.equal(r.text, `A ${ARROW} B`);
});

test('the On the way heading names its goal with the arrow of the face it is drawn in', () => {
	const [r] = lua(`local E = HopHopQuest.Engine
E.WayTo = function() return "Witchwing Talon" end
local strip = function(t) return (t:gsub("|c%x%x%x%x%x%x%x%x", ""):gsub("|r", "")) end
emit({ head = strip(HopHopQuest.UI.WayHead("On the way")) })`);
	assert.match(r.head, /^On the way {2}· {2}(->|→) Witchwing Talon$/);
});

// -- The source: no symbol outside the game font's set -----------------------------------------------------------------

// What the enUS game font draws, as far as the addon relies on it: Latin-1 and Windows-1252's punctuation. The ranges
// below are the ones a UI string reaches for by habit (arrows, signs, ticks, shapes, boxes of the symbol blocks, and
// the spaces of General Punctuation); the letters of Cyrillic and CJK translations are drawn in their own client fonts.
const SYMBOL = (c) => (c >= 0x2000 && c <= 0x2bff) || (c >= 0xfb00 && c <= 0xfb4f) || (c >= 0x1f000 && c <= 0x1faff);
const CP1252 = new Set([...'€‚ƒ„…†‡ˆ‰Š‹ŒŽ‘’“”•–—˜™š›œžŸ'].map((c) => c.codePointAt(0)));

// A symbol the source spells for a reason: the file and the code points it may hold, with the reason.
const KNOWN = {
	'addon/HopHopQuest/Theme/Theme.lua': { cps: [0x2248, 0x2192, 0x2194, 0x2713, 0x221e], why: '"≈" is chosen per face by Theme.Approx; the arrows, tick and infinity are the table Theme.GlyphText reads' },
	'addon/HopHopQuest/UI/UI.lua': { cps: [0x202f], why: 'a list of spaces to match around a quote, never drawn' },
	'addon/HopHopQuest_Options/UI/Looks/GuideWindow.lua': { cps: [0x2713], why: 'a help line quoting the "✓ N done" fold line: drawn by a Theme.Font string, so a face without "✓" shows "OK"' },
	'addon/HopHopQuest/UI/WhatsNew.lua': { cps: [0x221e], why: 'the "∞" of the Forever mark in a What\'s new line: drawn by a Theme.Font string, so a face without it shows "inf"' },
};
const SKIP_DIRS = new Set(['Libs', 'Locales', 'locales']);
const SKIP_ADDONS = /^HopHopQuest_(deDE|frFR|esES|esMX|ptBR|ruRU|koKR|zhCN|zhTW|Guides|Guides_Alliance|Guides_Horde|ItemDB|Nav|Nav_EK|Nav_Kalimdor)$/;

function luaFiles(dir, out = []) {
	for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
		if (e.isDirectory()) { if (!SKIP_DIRS.has(e.name)) luaFiles(path.join(dir, e.name), out); }
		else if (e.name.endsWith('.lua')) out.push(path.join(dir, e.name));
	}
	return out;
}

// The code points a line spells outside its comment: literal characters and "\ddd" byte escapes.
function symbols(line) {
	const code = line.replace(/--.*$/, '');
	const found = new Set();
	for (const ch of code) { const c = ch.codePointAt(0); if (SYMBOL(c) && !CP1252.has(c)) found.add(c); }
	for (const m of code.matchAll(/(?:\\\d{1,3})+/g)) {
		const bytes = Buffer.from([...m[0].matchAll(/\\(\d{1,3})/g)].map((x) => Number(x[1]) & 255));
		const s = bytes.toString('utf8');
		if (s.includes('�')) continue;
		for (const ch of s) { const c = ch.codePointAt(0); if (SYMBOL(c) && !CP1252.has(c)) found.add(c); }
	}
	return found;
}

test('no Lua source spells a symbol the game font may lack, unless KNOWN says why', () => {
	const bad = [];
	for (const name of fs.readdirSync(ADDON)) {
		if (SKIP_ADDONS.test(name) || !fs.statSync(path.join(ADDON, name)).isDirectory()) continue;
		for (const file of luaFiles(path.join(ADDON, name))) {
			const rel = path.relative(ROOT, file).split(path.sep).join('/');
			const allowed = new Set((KNOWN[rel] || {}).cps || []);
			fs.readFileSync(file, 'utf8').split('\n').forEach((line, i) => {
				for (const c of symbols(line)) if (!allowed.has(c)) bad.push(`${rel}:${i + 1} U+${c.toString(16).toUpperCase().padStart(4, '0')}`);
			});
		}
	}
	assert.deepEqual(bad, [], `these draw a box in a face without the glyph: use Theme.Arrow or ASCII, or list the file in KNOWN with the reason\n${bad.join('\n')}`);
});

test('every KNOWN entry still holds its symbol (a stale entry hides a new one)', () => {
	for (const [rel, k] of Object.entries(KNOWN)) {
		const seen = new Set();
		for (const line of fs.readFileSync(path.join(ROOT, rel), 'utf8').split('\n')) for (const c of symbols(line)) seen.add(c);
		for (const c of k.cps) assert.ok(seen.has(c), `${rel} no longer spells U+${c.toString(16)}: drop it from KNOWN (${k.why})`);
	}
});

test('Theme.Tick and a Theme.Font string: "✓" in Inter, "OK" in the game font; "∞" is "inf" there and kept in Fira Sans', () => {
	const [r] = lua(`local T = HopHopQuest.Theme
local function drawn(face, text)
	local fs = UIParent:CreateFontString(nil, "OVERLAY")
	T.Font(fs, "small")
	fs:SetFont(face, 12)
	fs:SetText(text)
	return fs:GetText()
end
emit({
	tickInter = T.Tick("${INTER}"), tickGame = T.Tick("${GAME}"), tickFira = T.Tick("${FIRA}"),
	foldGame = drawn("${GAME}", "\\226\\156\\147 3 done"), foldInter = drawn("${INTER}", "\\226\\156\\147 3 done"),
	infGame = drawn("${GAME}", "a small \\226\\136\\158 mark"), infFira = drawn("${FIRA}", "a small \\226\\136\\158 mark"),
})`);
	assert.deepEqual(r, {
		tickInter: '✓', tickGame: 'OK', tickFira: 'OK',
		foldGame: 'OK 3 done', foldInter: '✓ 3 done',
		infGame: 'a small inf mark', infFira: 'a small ∞ mark',
	});
});
