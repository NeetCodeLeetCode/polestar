'use strict';
// The addon's name in what a player reads is one setting: HopHopQuest.Brand.NAME (Core/Init.lua). Code, saved variables,
// folder names, slash commands and pack authors keep "HopHopQuest", so an upgrade keeps every setting. One rule, Brand.Text:
//   - L renders a key in the name, and stores a translation in the name when its key names the addon;
//   - the chat prefix, the TOC title, a pack's title and notes, a guide's text and a skin's description take it too.
// A source scan blocks a new hard-coded visible "HopHopQuest": a literal outside L["..."] and Brand.Text(...) counts against its file's
// baseline in tests/brand-name.baseline.json (identifiers, authors, diagnostics and tools). Lower a count when a literal
// goes; a count over the baseline fails. UPDATE_BRAND_BASELINE=1 rewrites the file.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { runAddon, ROOT } = require('./helpers/lua');

const ADDON = path.join(ROOT, 'addon');
const BASELINE = path.join(__dirname, 'brand-name.baseline.json');
const NAME = 'HopHopQuest';

const lua = (script) => runAddon({ stubs: ['stub_world.lua'], addons: [{ name: 'HopHopQuest', files: ['Core/Init.lua'] }], script }).emitted;

test('Brand.Text names the addon, and leaves code, paths, folders, authors and the original project\'s products alone', () => {
	const cases = [
		['HopHopQuest', NAME],
		["HopHopQuest's arrow", `${NAME}'s arrow`],
		['Hide/show HopHopQuest', `Hide/show ${NAME}`],
		['|cff4fd1c5HopHopQuest|r: ', `|cff4fd1c5${NAME}|r: `],
		['the HopHopQuest Plus guide', `the ${NAME} Plus guide`],
		['HopHopQuest: NPC services', `${NAME}: NPC services`],
		['HopHopQuest-Ringe', `${NAME}-Ringe`],
		['HopHopQuest 记录器', `${NAME} 记录器`],
		['Type /hophopquest hide', 'Type /hophopquest hide'],
		['Interface/AddOns/HopHopQuest/Core', 'Interface/AddOns/HopHopQuest/Core'],
		['Interface\\AddOns\\HopHopQuest', 'Interface\\AddOns\\HopHopQuest'],
		['HopHopQuest_Codex is missing', 'HopHopQuest_Codex is missing'],
		['HopHopQuestDB', 'HopHopQuestDB'],
		['X-HopHopQuest-Needs', 'X-HopHopQuest-Needs'],
		['HopHopQuest.Brand', `${NAME}.Brand`],
		['Polestar Client can update it', 'Polestar Client can update it'],
		['Polestar-Client', 'Polestar-Client'],
		['the Polestar Discord', 'the Polestar Discord'],
		["Polestar's Discord or GitHub", "Polestar's Discord or GitHub"],
		['Polestar on Discord', 'Polestar on Discord'],
		['Polestar Forge builds it', 'Polestar Forge builds it'],
		['delete every HopHopQuest folder in AddOns', 'delete every HopHopQuest folder in AddOns'],
		['HopHopQuest and Polestar Client', `${NAME} and Polestar Client`],
		['no name here', 'no name here'],
	];
	const out = lua(`local cases = {${cases.map(([a]) => JSON.stringify(a)).join(',')}}
local got = {}
for i, c in ipairs(cases) do got[i] = HopHopQuest.Brand.Text(c) end
emit({ short = HopHopQuest.Brand.Short("Open HopHopQuest settings"), got = got, nonString = { HopHopQuest.Brand.Text(5) == 5, HopHopQuest.Brand.Text(nil) == nil }, name = HopHopQuest.Brand.NAME, addon = HopHopQuest.name })`)[0];
	assert.deepEqual(out.got, cases.map(([, b]) => b));
	assert.deepEqual(out.nonString, [true, true]);
	assert.equal(out.short, 'Open HHQ settings', 'a tight spot (a key binding in the client\'s list) says HHQ');
	assert.equal(out.name, NAME);
	assert.equal(out.addon, 'HopHopQuest', 'the addon folder name stays: saved variables and addon lookups use it');
});

test('L: a key and a translation read in the name; a key without the addon\'s name keeps its translation as written', () => {
	const out = lua(`local L = HopHopQuest.L
L["HopHopQuest rings"] = "HopHopQuest-Ringe"
L["Other text"] = "Text mit HopHopQuest"
L["The Polestar Discord"] = "Der Polestar-Discord"
emit({ L["HopHopQuest rings"], rawget(L, "HopHopQuest rings"), L["A HopHopQuest window"], L["Other text"], L["The Polestar Discord"], L["HopHopQuest_Codex"], L["Missing key"] })`)[0];
	assert.deepEqual(out, [`${NAME}-Ringe`, `${NAME}-Ringe`, `A ${NAME} window`, 'Text mit HopHopQuest', 'Der Polestar-Discord', 'HopHopQuest_Codex', 'Missing key']);
});

test('the chat prefix, the slash commands and the main TOC title use the name', () => {
	const [out] = lua(`stub.messages = {}
HopHopQuest.Print("hello")
emit({ said = stub.messages, slash = { SLASH_HOPHOPQUEST1, SLASH_HOPHOPQUEST2, SLASH_HOPHOPQUEST3, SLASH_HOPHOPQUEST4, SLASH_HOPHOPQUEST5 }, same = SlashCmdList.HOPHOPQUEST == HopHopQuest.RunCommand })`);
	assert.deepEqual(out.said, [`|cff4fd1c5${NAME}|r: hello`]);
	assert.deepEqual(out.slash, ['/hophopquest', '/pole', '/ps', '/hophopquest', '/hhq']);
	assert.equal(out.same, true);
	const toc = fs.readFileSync(path.join(ADDON, 'HopHopQuest', 'HopHopQuest.toc'), 'utf8');
	const titles = [...toc.matchAll(/^## Title(?:-\w+)?: (.*)$/gm)].map((m) => m[1]);
	assert.equal(titles.length, 10);
	assert.ok(titles.every((t) => t === NAME), titles.join(', '));
	assert.match(toc, /^## SavedVariables: HopHopQuestDB, HopHopQuestLanguage, HopHopQuestFlightsDB$/m, 'saved variables keep their names');
});

// ---- the source rule ----

function luaFiles(dir, out = []) {
	for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
		const p = path.join(dir, e.name);
		if (e.isDirectory()) luaFiles(p, out);
		else if (e.name.endsWith('.lua')) out.push(p);
	}
	return out;
}

// Not scanned: language folders (their values go through L's store and the guide text renderer), generated guide and pack
// files (author fields; the texts go through the renderer), and the addons with a face of their own: the Recorder and
// the Arcade have their own L, and the skin example is a template for authors.
const SKIPPED = /^(HopHopQuest_(deDE|esES|esMX|frFR|koKR|ptBR|ruRU|zhCN|zhTW|Recorder|Arcade|Skin_Example)\/|.*\/(Guides|Pack)\.lua$)/;
const VISIBLE = /(^|[^\w/\\.-]|\|c[0-9a-fA-F]{8})HopHopQuest(?![\w])(?! (Client|Forge|Discord|folder)|-(Client|Discord)| on Discord|'s Discord)/;
const LITERAL = /"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'/g;

function hardCoded() {
	const counts = {};
	for (const file of luaFiles(ADDON)) {
		const rel = path.relative(ADDON, file).split(path.sep).join('/');
		if (SKIPPED.test(rel)) continue;
		for (const line of fs.readFileSync(file, 'utf8').split('\n')) {
			if (/^\s*--/.test(line)) continue;
			for (const lit of line.match(LITERAL) || []) {
				if (!VISIBLE.test(lit)) continue;
				if (line.includes(`L[${lit}`) || line.includes(`L[ ${lit}`) || line.includes('Brand.Text(')) continue;
				counts[rel] = (counts[rel] || 0) + 1;
			}
		}
	}
	return counts;
}

test('no new hard-coded visible "HopHopQuest" outside L["..."]: every file stays within its baseline', () => {
	const found = hardCoded();
	if (process.env.UPDATE_BRAND_BASELINE) {
		const sorted = Object.fromEntries(Object.keys(found).sort().map((k) => [k, found[k]]));
		fs.writeFileSync(BASELINE, JSON.stringify(sorted, null, '\t') + '\n');
	}
	const baseline = JSON.parse(fs.readFileSync(BASELINE, 'utf8'));
	const over = Object.keys(found).filter((f) => found[f] > (baseline[f] || 0)).map((f) => `${f}: ${found[f]} literals, baseline ${baseline[f] || 0}`);
	assert.deepEqual(over, [], 'a player-visible text takes the name through L["..."] or HopHopQuest.Brand.Text / HopHopQuest.Brand.NAME (Core/Init.lua); an identifier, author or diagnostic line goes in the baseline');
});

test('the name as a title is text from one component (W.Wordmark), never a texture of the old name', () => {
	const hits = [];
	const walk = (dir) => {
		for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
			const f = path.join(dir, e.name);
			if (e.isDirectory()) walk(f);
			else if (f.endsWith('.lua') && /"wordmark(-small)?"/.test(fs.readFileSync(f, 'utf8'))) hits.push(path.relative(ROOT, f));
		}
	};
	walk(ADDON);
	assert.deepEqual(hits, [], 'draw the name with W.Wordmark; the old art says HopHopQuest');
});
