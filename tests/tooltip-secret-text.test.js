'use strict';
// A game tooltip's line text is a secret value while the tooltip shows a map pin of another addon or a unit in a
// fight: indexing it ("text:find") raises "attempt to index local 'text' (a secret string value, while execution
// tainted by 'HopHopQuest')". One reader, ns.TextOf, gives text a region holds as a string, or nil for a secret
// one. Every reader of text HopHopQuest did not write goes through it.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { runAddon, ROOT } = require('./helpers/lua');

const ADDON = path.join(ROOT, 'addon');
const RU = 'function GetLocale() return "ruRU" end\nSTANDARD_TEXT_FONT = "Fonts\\\\FRIZQT___CYR.TTF"';

function lua(script, before = '') {
	return runAddon({ stubs: ['stub_world.lua'], before, addons: ['HopHopQuest'], login: true, script }).emitted;
}

// A secret string as the client has it: the test is issecretvalue, and any use of it raises.
const SECRET = `local secret = setmetatable({}, { __index = function() error("attempt to index local 'text' (a secret string value, while execution tainted by 'HopHopQuest')") end })
issecretvalue = function(v) return v == secret end`;

test('Theme.TipDots passes a secret tooltip line over and still fixes the others', () => {
	const script = `${SECRET}
local a = UIParent:CreateFontString("PsTipTextLeft1", "OVERLAY")
a:SetFont(STANDARD_TEXT_FONT, 12, "")
a.GetText = function() return secret end
local b = UIParent:CreateFontString("PsTipTextLeft2", "OVERLAY")
b:SetFont(STANDARD_TEXT_FONT, 12, "")
b:SetText("Dungeon \\194\\183 Levels 15-20")
local tip = { GetName = function() return "PsTip" end, NumLines = function() return 2 end }
local ok, err = pcall(HopHopQuest.Theme.TipDots, tip)
emit({ ok = ok, err = err, second = b:GetText() })`;
	const [r] = lua(script, RU);
	assert.equal(r.ok, true, r.err);
	assert.equal(r.second, 'Dungeon - Levels 15-20');
});

test('Theme.TipDots and the font hooks need nothing of Compat (tests stand in a smaller Compat)', () => {
	const script = `HopHopQuest.Compat = {}
local fs = UIParent:CreateFontString("PsTipTextLeft1", "OVERLAY")
HopHopQuest.Theme.Font(fs, "body")
fs:SetText("Dungeon \\194\\183 Levels 15-20")
local tip = { GetName = function() return "PsTip" end, NumLines = function() return 1 end }
emit({ pcall(HopHopQuest.Theme.TipDots, tip) })`;
	assert.equal(lua(script)[0][0], true);
});

test('Theme.TipDots passes a secret line count over', () => {
	const script = `${SECRET}
local tip = { GetName = function() return "PsTip" end, NumLines = function() return secret end }
emit({ pcall(HopHopQuest.Theme.TipDots, tip) })`;
	assert.equal(lua(script)[0][0], true);
});

test('ns.TextOf: a string as given, nil for a secret value, a region without text, or a non-string', () => {
	const script = `${SECRET}
local T = HopHopQuest.TextOf
emit({ T({ GetText = function() return "a" end }), T({ GetText = function() return secret end }) == nil,
	T({}) == nil, T(nil) == nil, T({ GetText = function() return 5 end }) == nil })`;
	assert.deepEqual(lua(script)[0], ['a', true, true, true, true]);
});

function luaFiles(dir, out = []) {
	for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
		const p = path.join(dir, e.name);
		if (e.isDirectory()) luaFiles(p, out);
		else if (e.name.endsWith('.lua')) out.push(p);
	}
	return out;
}

// Code that reads text the game or another addon drew. Each line that asks for it names ns.TextOf.
const FOREIGN = [
	['HopHopQuest', 'Theme', 'Theme.lua'],
	['HopHopQuest', 'Quests', 'QuestPathMarks.lua'],
	['HopHopQuest', 'Quests', 'KeptFor.lua'],
	['HopHopQuest', 'Quests', 'QuestGuides.lua'],
	['HopHopQuest', 'Quests', 'Tooltips.lua'],
	['HopHopQuest', 'Quests', 'DeleteWarning.lua'],
	['HopHopQuest', 'UI', 'GameMenu.lua'],
];

test('no raw GetText call in the code that reads the game\'s or another addon\'s text', () => {
	const raw = [];
	for (const parts of FOREIGN) {
		const file = path.join(ADDON, ...parts);
		fs.readFileSync(file, 'utf8').split('\n').forEach((text, i) => {
			if (/^\s*--/.test(text)) return;
			if (/GetText\s*\(/.test(text) && !/TextOf/.test(text)) raw.push(`${path.relative(ROOT, file)}:${i + 1}: ${text.trim()}`);
		});
	}
	assert.deepEqual(raw, [], `raw text reads, use ns.TextOf:\n${raw.join('\n')}`);
});

test('a tooltip line name (TextLeft, TextRight) is built only by Theme.TipDots', () => {
	const hits = [];
	for (const file of luaFiles(ADDON)) {
		fs.readFileSync(file, 'utf8').split('\n').forEach((text, i) => {
			if (/^\s*--/.test(text) || !/Text(Left|Right)\b/.test(text)) return;
			if (/Theme[\\/]Theme\.lua$/.test(file) && /SIDES = /.test(text)) return;
			hits.push(`${path.relative(ROOT, file)}:${i + 1}: ${text.trim()}`);
		});
	}
	assert.deepEqual(hits, [], `tooltip lines read outside Theme.TipDots:\n${hits.join('\n')}`);
});

test('any tooltip text read in the addon asks ns.TextOf', () => {
	const hits = [];
	for (const file of luaFiles(ADDON)) {
		fs.readFileSync(file, 'utf8').split('\n').forEach((text, i) => {
			if (/^\s*--/.test(text)) return;
			if (/\b(GameTooltip|ItemRefTooltip|tooltip|tip)\w*:GetText\(/i.test(text)) hits.push(`${path.relative(ROOT, file)}:${i + 1}: ${text.trim()}`);
		});
	}
	assert.deepEqual(hits, [], hits.join('\n'));
});
