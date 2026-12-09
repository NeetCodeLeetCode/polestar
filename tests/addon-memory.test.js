'use strict';
// The client refuses a secure (Blizzard) addon's memory count with an error, and BugGrabber reports it as the caller's
// taint (the 2026-12-05 report: 11 errors from HopHopQuest_Diagnostics on Blizzard_PlayerChoice). Core/Compat.lua (Compat.AddonMemory) is
// the one door to the count: it leaves secure addons out and catches a refusal. This test fails on a raw
// GetAddOnMemoryUsage call (or a raw UpdateAddOnMemoryUsage call) in any other addon file. Read memory through
// ns.Compat.AddonMemory (HopHopQuest.Compat.AddonMemory outside HopHopQuest's own addons) instead.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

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

// A line without its comment and its strings.
function code(line) {
	return line.replace(/"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'/g, '""').replace(/--.*$/, '');
}

const RAW = /(?<![\w.:])(GetAddOnMemoryUsage|UpdateAddOnMemoryUsage)\b/;

function rawCalls() {
	const found = [];
	for (const file of luaFiles(ADDON)) {
		const rel = path.relative(ADDON, file);
		if (rel === DOOR) continue;
		fs.readFileSync(file, 'utf8').split('\n').forEach((line, i) => {
			if (RAW.test(code(line))) found.push(`${rel}:${i + 1}: ${line.trim()}`);
		});
	}
	return found;
}

test('only Compat.AddonMemory (Core/Compat.lua) calls the client\'s addon memory functions', () => {
	assert.deepEqual(rawCalls(), [], 'read an addon\'s memory through ns.Compat.AddonMemory (see Core/Compat.lua)');
});

test('the door leaves secure addons out and catches a refusal', () => {
	const lua = fs.readFileSync(path.join(ADDON, DOOR), 'utf8');
	assert.match(lua, /\^blizzard_/);
	assert.match(lua, /pcall\(GetAddOnMemoryUsage/);
});

test('the scan sees a raw call', () => {
	assert.ok(RAW.test(code('local kb = GetAddOnMemoryUsage(name)')));
	assert.ok(RAW.test(code('UpdateAddOnMemoryUsage()')));
	assert.ok(RAW.test(code('pcall(GetAddOnMemoryUsage, name)')));
	assert.ok(!RAW.test(code('-- GetAddOnMemoryUsage(name)')));
	assert.ok(!RAW.test(code('ns.Compat.AddonMemory.Get(name)')));
});
