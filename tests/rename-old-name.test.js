'use strict';
// What still answers to the addon's old name (Core/OldName.lua): old TOC keys and the old global name.
// Nothing saved under the old name moves: the rename is a fresh install and setup opens.
// This test keeps the old name on purpose.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { runAddon, ROOT } = require('./helpers/lua');

const lua = (script, before) => runAddon({
	stubs: ['stub_world.lua'],
	before,
	addons: [{ name: 'HopHopQuest', files: ['Core/Init.lua', 'Core/OldName.lua', 'Core/Compat.lua', 'Core/AddonLog.lua', 'Core/Data.lua'] }],
	script,
}).emitted;

test('meta: the new TOC key first, the old key when the new is empty, any other key as it is', () => {
	const [out] = lua(`stub.addonMeta = { Skin = { ["X-HopHopQuest-Skin"] = "new", ["X-Polestar-Skin"] = "old" }, Old = { ["X-Polestar-Skin"] = "old" },
	Plain = { Title = "t", ["X-Polestar-Title"] = "no" } }
C_AddOns.GetAddOnMetadata = function(a, k) return stub.addonMeta[a] and stub.addonMeta[a][k] end
local M = HopHopQuest.OldName.Meta
emit({ M("Skin", "X-HopHopQuest-Skin"), M("Old", "X-HopHopQuest-Skin"), M("Plain", "Title"), M("Plain", "X-HopHopQuest-Nothing") or "nil" })`);
	assert.deepEqual(out, ['new', 'old', 't', 'nil']);
});

test('the old global name is the addon table', () => {
	const [out] = lua('emit({ same = _G["Pole" .. "star"] == HopHopQuest })');
	assert.deepEqual(out, { same: true });
});

test('settings saved under the old name are left alone: the new addon starts fresh and nothing adopts them', () => {
	const [out] = runAddon({
		stubs: ['stub_world.lua'],
		addons: ['HopHopQuest'],
		saved: { HopHopQuest: 'PolestarDB = { schema = 1, settings = { x = "polestar" } }; PolestarCharDB = { seen = true }' },
		script: 'emit({ newAccount = HopHopQuest.IsNewAccount(), newCharacter = HopHopQuest.IsNewCharacter(), old = PolestarDB.settings.x })',
	}).emitted;
	assert.deepEqual(out, { newAccount: true, newCharacter: true, old: 'polestar' });
});

test('old folders: a first-party folder with the old name beside the new one is switched off and named in one chat line', () => {
	const [out] = lua(`stub.addons = { { name = "HopHopQuest" }, { name = "Polestar" }, { name = "HopHopQuest_Guides" }, { name = "Polestar_Guides" },
	{ name = "Polestar_Skin_Theirs" }, { name = "Polestar_Recorder" } }
stub.chat = {}
local lines = {}
DEFAULT_CHAT_FRAME.AddMessage = function(_, text) lines[#lines + 1] = text end
local found = HopHopQuest.OldName.Guard()
emit({ found = found, off = stub.disabledAddOns, lines = #lines, text = lines[1] })`);
	assert.deepEqual(out.found, ['Polestar', 'Polestar_Guides']);
	assert.deepEqual(out.off, ['Polestar', 'Polestar_Guides']);
	assert.equal(out.lines, 1);
	assert.match(out.text, /Delete them from Interface.AddOns, then type \/reload/);
	assert.match(out.text, /Polestar, Polestar_Guides/);
});

test('old folders: nothing installed under the old name says nothing and switches nothing off', () => {
	const [out] = lua(`stub.addons = { { name = "HopHopQuest" }, { name = "HopHopQuest_Guides" }, { name = "Polestar_Skin_Theirs" } }
local lines = 0
DEFAULT_CHAT_FRAME.AddMessage = function() lines = lines + 1 end
local found = HopHopQuest.OldName.Guard()
emit({ found = #found, off = stub.disabledAddOns == nil, lines = lines })`);
	assert.deepEqual(out, { found: 0, off: true, lines: 0 });
});

test('old folders: a client that names a missing addon with the reason MISSING does not make a twin out of it', () => {
	const [out] = lua(`stub.addons = { { name = "HopHopQuest" }, { name = "Polestar_Skin_Theirs" } }
C_AddOns.DoesAddOnExist = nil
local info = C_AddOns.GetAddOnInfo
C_AddOns.GetAddOnInfo = function(key)
	local name, a, b, c, reason = info(key)
	if name == nil and type(key) == "string" then return key, key, "", false, "MISSING", "INSECURE", false end
	return name, a, b, c, reason, "INSECURE", false
end
local found = HopHopQuest.OldName.Guard()
emit({ found = #found, off = stub.disabledAddOns == nil })`);
	assert.deepEqual(out, { found: 0, off: true });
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

test('no shipped folder keeps the old name: the zip holds no stub', () => {
	assert.equal(fs.existsSync(path.join(ROOT, 'legacy')), false);
	assert.deepEqual(fs.readdirSync(path.join(ROOT, 'addon')).filter((n) => /^polestar/i.test(n)), []);
});
