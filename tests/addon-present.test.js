'use strict';
// "Is that other addon there?" has one answer: Compat.AddOnPresent (Core/Compat.lua). It counts an addon that is
// loaded, loadable after HopHopQuest, or loadable on demand (Compat.ON_DEMAND: reasons DEMAND_LOADED and
// DEP_DEMAND_LOADED). Journey.lua (TomTom), Arcade.lua (Freedoom Arcade), Gamepad.lua (Easy Controller) and the
// Options Recorder row each kept a copy of part of that rule. This test fails on a call that asks the client about
// an addon by a literal name, and on a second list of the on-demand reasons, in any file but Compat.lua.
// Ask ns.Compat.AddOnPresent(name) instead (HopHopQuest.Compat.AddOnPresent outside HopHopQuest's own addons).

const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { runAddon } = require('./helpers/lua');
const { findLua } = require('../tools/lib/lua');

const ADDON = path.join(__dirname, '..', 'addon');
const DOOR = path.join('HopHopQuest', 'Core', 'Compat.lua');

function luaFiles(dir) {
	const out = [];
	for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
		const p = path.join(dir, e.name);
		if (e.isDirectory()) out.push(...luaFiles(p));
		else if (e.name.endsWith('.lua')) out.push(p);
	}
	return out;
}

// A line without its comment; strings stay, the rule reads the literal name.
function code(line) {
	return line.replace(/--.*$/, '');
}

const LITERAL_NAME = /\b(IsAddOnLoaded|GetAddOnInfo|DoesAddOnExist)\(\s*["']/;
const DEMAND_REASON = /DEMAND_LOADED/;

function copies() {
	const found = [];
	for (const file of luaFiles(ADDON)) {
		const rel = path.relative(ADDON, file);
		if (rel === DOOR) continue;
		fs.readFileSync(file, 'utf8').split('\n').forEach((line, i) => {
			const c = code(line);
			if (LITERAL_NAME.test(c) || DEMAND_REASON.test(c)) found.push(`${rel}:${i + 1}: ${line.trim()}`);
		});
	}
	return found;
}

test('only Compat.AddOnPresent (Core/Compat.lua) asks the client whether a named addon is there', () => {
	assert.deepEqual(copies(), [], 'ask ns.Compat.AddOnPresent(name), and read the on-demand reasons from Compat.ON_DEMAND');
});

test('the scan sees a copy', () => {
	assert.ok(LITERAL_NAME.test(code('if A.IsAddOnLoaded("TomTom") then')));
	assert.ok(LITERAL_NAME.test(code("C_AddOns.GetAddOnInfo('TomTom')")));
	assert.ok(DEMAND_REASON.test(code('if reason == "DEMAND_LOADED" then')));
	assert.ok(!LITERAL_NAME.test(code('local ok, loaded = pcall(isLoaded, pack)')));
	assert.ok(!LITERAL_NAME.test(code('-- A.IsAddOnLoaded("TomTom")')));
	assert.ok(!LITERAL_NAME.test(code('A.IsAddOnLoaded(name)')));
});

const skip = (() => {
	try {
		findLua();
		return false;
	} catch {
		return 'no Lua 5.1';
	}
})();

test('an addon is present when loaded, loadable, or loadable on demand, and not when off or missing', { skip }, () => {
	runAddon({
		addons: ['HopHopQuest'],
		stubs: ['stub_world.lua'],
		login: true,
		script: `
local P = HopHopQuest.Compat.AddOnPresent
assert(not P("NoSuchAddon"), "a missing addon is present")
local addon = { name = "OtherAddon", reason = "DISABLED" }
stub.addons[#stub.addons + 1] = addon
local exists = C_AddOns.DoesAddOnExist
function C_AddOns.DoesAddOnExist(name) return name == "OtherAddon" or (exists and exists(name)) or false end
assert(not P("OtherAddon"), "a disabled addon is present")
addon.reason = "DEP_MISSING"
assert(not P("OtherAddon"), "an addon with a missing dependency is present")
addon.reason = "DEMAND_LOADED"
assert(P("OtherAddon"), "an addon that loads on demand is not present")
addon.reason = "DEP_DEMAND_LOADED"
assert(P("OtherAddon"), "an addon behind one that loads on demand is not present")
addon.reason = nil
assert(P("OtherAddon"), "an enabled addon is not present")
assert(HopHopQuest.Compat.ON_DEMAND.DEMAND_LOADED and HopHopQuest.Compat.ON_DEMAND.DEP_DEMAND_LOADED, "the reasons list is missing")`,
	});
});
