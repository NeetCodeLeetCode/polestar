'use strict';
// The bridge from the addon's old name (Core/OldName.lua, legacy/addons): settings saved under the old
// saved variable names move once and never over a new table; key binds move once; old TOC keys still work.
// Files under legacy/ and this test keep the old name on purpose.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { runAddon, ROOT } = require('./helpers/lua');

const lua = (script, before) => runAddon({
	stubs: ['stub_world.lua'],
	before,
	addons: [{ name: 'HopHopQuest', files: ['Core/Init.lua', 'Core/OldName.lua'] }],
	script,
}).emitted;

test('convert: the old name becomes the new one in every case, and the maintainer\'s names stay', () => {
	const [out] = lua(`local C = HopHopQuest.OldName.Convert
emit({ C("polestar"), C("polestar-experimental"), C("Polestar_Guides"), C("POLESTAR_TOGGLE"), C("none"),
	C("https://discord.gg/polestar and fitzforge/polestar"), C("Polestar Client"), C("a polestar.guide link"), C("Polestar Plus guide") })`);
	assert.deepEqual(out, ['hophopquest', 'hophopquest-experimental', 'HopHopQuest_Guides', 'HOPHOPQUEST_TOGGLE', 'none',
		'https://discord.gg/polestar and fitzforge/polestar', 'Polestar Client', 'a polestar.guide link', 'HopHopQuest Plus guide']);
});

test('adopt: a nil variable takes the old table, converted, and the old table stays as it was', () => {
	const [out] = lua(`PolestarDB = { settings = { skin = "polestar", ["polestar.pack"] = true }, n = 3 }
HopHopQuestDB = nil
local ok = HopHopQuest.OldName.Adopt("HopHopQuestDB")
emit({ ok = ok, skin = HopHopQuestDB.settings.skin, key = HopHopQuestDB.settings["hophopquest.pack"], n = HopHopQuestDB.n,
	oldSkin = PolestarDB.settings.skin, same = HopHopQuestDB == PolestarDB, list = HopHopQuest.OldName.Adopted() })`);
	assert.deepEqual(out, { ok: true, skin: 'hophopquest', key: true, n: 3, oldSkin: 'polestar', same: false, list: ['HopHopQuestDB'] });
});

test('adopt: an existing new table wins, even an empty one, and a string setting moves too', () => {
	const [out] = lua(`PolestarDB = { settings = { a = 1 } }
HopHopQuestDB = {}
PolestarLanguage = "deDE"
local one = HopHopQuest.OldName.Adopt("HopHopQuestDB")
local two = HopHopQuest.OldName.Adopt("HopHopQuestLanguage")
local three = HopHopQuest.OldName.Adopt("HopHopQuestFlightsDB")
emit({ one = one, two = two, three = three, empty = next(HopHopQuestDB) == nil, lang = HopHopQuestLanguage })`);
	assert.deepEqual(out, { one: false, two: true, three: false, empty: true, lang: 'deDE' });
});

test('adopt: a table the files made while loading is replaced, a raw log keeps its text', () => {
	const [out] = lua(`local made = {}
HopHopQuestDB = made
PolestarDB = { settings = {} }
PolestarSessionLogDB = { format = 1, sessions = { { note = "polestar said" } } }
local a = HopHopQuest.OldName.Adopt("HopHopQuestDB", made)
local b = HopHopQuest.OldName.Adopt("HopHopQuestSessionLogDB", nil, true)
emit({ a = a, b = b, replaced = HopHopQuestDB ~= made, note = HopHopQuestSessionLogDB.sessions[1].note,
	copied = HopHopQuestSessionLogDB ~= PolestarSessionLogDB })`);
	assert.deepEqual(out, { a: true, b: true, replaced: true, note: 'polestar said', copied: true });
});

test('adopt: the main addon moves its settings at ADDON_LOADED and counts the account as old', () => {
	const [out] = runAddon({
		stubs: ['stub_world.lua'],
		addons: ['HopHopQuest'],
		saved: { HopHopQuest: 'PolestarDB = { schema = 1, settings = { x = "polestar" } }; PolestarCharDB = { seen = true }' },
		script: 'emit({ x = HopHopQuest.DB().settings.x, newAccount = HopHopQuest.IsNewAccount(), newCharacter = HopHopQuest.IsNewCharacter() })',
	}).emitted;
	assert.deepEqual(out, { x: 'hophopquest', newAccount: false, newCharacter: false });
});

test('meta: the new TOC key first, the old key when the new is empty, any other key as it is', () => {
	const [out] = lua(`stub.addonMeta = { Skin = { ["X-HopHopQuest-Skin"] = "new", ["X-Polestar-Skin"] = "old" }, Old = { ["X-Polestar-Skin"] = "old" },
	Plain = { Title = "t", ["X-Polestar-Title"] = "no" } }
C_AddOns.GetAddOnMetadata = function(a, k) return stub.addonMeta[a] and stub.addonMeta[a][k] end
local M = HopHopQuest.OldName.Meta
emit({ M("Skin", "X-HopHopQuest-Skin"), M("Old", "X-HopHopQuest-Skin"), M("Plain", "Title"), M("Plain", "X-HopHopQuest-Nothing") or "nil" })`);
	assert.deepEqual(out, ['new', 'old', 't', 'nil']);
});

test('key binds: each key on an old name moves to the new name once, per character', () => {
	const [out] = lua(`local keys = { POLESTAR_TOGGLE = { "F5" }, ["CLICK PolestarStepButton:LeftButton"] = { "ALT-S", "SHIFT-S" } }
local action, saved, sets = {}, 0, {}
for old, list in pairs(keys) do for _, k in ipairs(list) do action[k] = old end end
function GetBindingKey(name) local out = {} for k, a in pairs(action) do if a == name then out[#out + 1] = k end end table.sort(out) return unpack(out) end
function GetBindingAction(k) return action[k] or "" end
function SetBinding(k, a) sets[#sets + 1] = k .. "=" .. a action[k] = a return true end
function SaveBindings() saved = saved + 1 end
function GetCurrentBindingSet() return 1 end
local first = HopHopQuest.OldName.MoveBindings()
local second = HopHopQuest.OldName.MoveBindings()
table.sort(sets)
emit({ first = first, second = second, sets = sets, saved = saved, flag = HopHopQuest.CharState().bindingsMoved })`);
	assert.deepEqual(out, { first: 3, second: 0, sets: ['ALT-S=CLICK HopHopQuestStepButton:LeftButton', 'F5=HOPHOPQUEST_TOGGLE', 'SHIFT-S=CLICK HopHopQuestStepButton:LeftButton'], saved: 1, flag: 1 });
});

test('key binds: in a fight nothing moves and the flag stays down', () => {
	const [out] = lua(`stub.inCombat = true
function GetBindingKey() end function GetBindingAction() return "" end function SetBinding() return true end
function SaveBindings() end function GetCurrentBindingSet() return 1 end
emit({ moved = HopHopQuest.OldName.MoveBindings() == nil, flag = HopHopQuest.CharState().bindingsMoved == nil })`);
	assert.deepEqual(out, { moved: true, flag: true });
});

test('stubs: each stub folder that is installed loads at file load, the others are skipped', () => {
	const [out] = lua(`local loaded = {}
C_AddOns.GetAddOnInfo = function(name) if name == "Polestar" or name == "Polestar_Recorder" then return name end end
C_AddOns.LoadAddOn = function(name) loaded[#loaded + 1] = name return true end
HopHopQuest.OldName.LoadStubs()
emit(loaded)`);
	assert.deepEqual(out, ['Polestar', 'Polestar_Recorder']);
});

// ---- the files agree with each other ----

const read = (...p) => fs.readFileSync(path.join(ROOT, ...p), 'utf8');
const toOld = (s) => s.replace(/HopHopQuest/g, 'Polestar').replace(/HOPHOPQUEST/g, 'POLESTAR');
const savedOf = (toc) => [...toc.matchAll(/^## SavedVariables(?:PerCharacter)?: (.*)$/gm)].flatMap((m) => m[1].split(',').map((s) => s.trim()));

test('the stub folders declare exactly the old saved variables of the addon folders', () => {
	for (const [stub, addon] of [['Polestar', 'HopHopQuest'], ['Polestar_Recorder', 'HopHopQuest_Recorder'], ['Polestar_Diagnostics', 'HopHopQuest_Diagnostics'],
		['Polestar_SessionLog', 'HopHopQuest_SessionLog'], ['Polestar_Arcade', 'HopHopQuest_Arcade']]) {
		const stubToc = read('legacy', 'addons', stub, `${stub}.toc`);
		const wanted = savedOf(read('addon', addon, `${addon}.toc`)).map(toOld).sort();
		assert.deepEqual(savedOf(stubToc).sort(), wanted, stub);
		assert.match(stubToc, /^## LoadOnDemand: 1$/m, `${stub} loads on demand: the addon loads it at file load`);
	}
});

test('the key bind list, the addons\' Bindings.xml and the stubs\' Bindings.xml agree', () => {
	const names = (...parts) => [...read(...parts).matchAll(/<Binding name="([^"]+)"/g)].map((m) => m[1]).sort();
	const own = [...names('addon', 'HopHopQuest', 'Bindings.xml'), ...names('addon', 'HopHopQuest_Recorder', 'Bindings.xml')].sort();
	const [listed] = lua('emit(HopHopQuest.OldName.ACTIONS)');
	assert.deepEqual([...listed].sort(), own);
	const wanted = own.filter((n) => !n.startsWith('CLICK ')).map(toOld).sort();
	const stubs = ['Polestar', 'Polestar_Recorder'];
	assert.deepEqual(stubs.flatMap((s) => names('legacy', 'addons', s, 'Bindings.xml')).sort(), wanted);
	for (const stub of stubs) {
		const declared = names('legacy', 'addons', stub, 'Bindings.xml');
		const named = [...read('legacy', 'addons', stub, 'Names.lua').matchAll(/^BINDING_NAME_(\w+) =/gm)].map((m) => m[1]).sort();
		assert.deepEqual(named, declared, stub);
		const toc = read('legacy', 'addons', stub, `${stub}.toc`);
		assert.match(toc, /^Names\.lua$/m, stub);
		assert.match(toc, /^Bindings\.xml$/m, stub);
	}
});

test('a stub folder whose old folder had a Bindings.xml keeps one, so the client\'s cached lookup finds it', () => {
	for (const folder of ['Polestar', 'Polestar_Recorder']) {
		assert.ok(fs.existsSync(path.join(ROOT, 'legacy', 'addons', folder, 'Bindings.xml')), folder);
	}
});

test('the addon reads TOC keys of its own form through OldName.Meta only', () => {
	const bad = [];
	const walk = (dir) => {
		for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
			const p = path.join(dir, e.name);
			if (e.isDirectory()) walk(p);
			else if (e.name.endsWith('.lua') && /GetAddOnMetadata\([^)]*"X-HopHopQuest-/.test(fs.readFileSync(p, 'utf8'))) bad.push(path.relative(ROOT, p));
		}
	};
	walk(path.join(ROOT, 'addon'));
	assert.deepEqual(bad, [], 'read an X-HopHopQuest- TOC key with HopHopQuest.OldName.Meta, so old skin and pack TOCs keep working');
});
