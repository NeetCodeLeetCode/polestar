'use strict';
// docs/SCENARIOS.md keeps up with the scenario kit: every rule of tests/lua/scenario_rules.lua has a row in the rules
// table, every row names a rule that exists, and every event kind of tests/lua/scenario.lua is listed in "Add a
// scenario". Plain Node: no Lua, no game data.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.join(__dirname, '..');
const read = (rel) => fs.readFileSync(path.join(ROOT, rel), 'utf8');

const rules = [...read('tests/lua/scenario_rules.lua').matchAll(/SCN\.rule\(\s*"([^"]+)"/g)].map((m) => m[1]);
const doc = read('docs/SCENARIOS.md');
const rows = [...doc.matchAll(/^\| `([a-z0-9-]+)` \|/gm)].map((m) => m[1]);

test('every scenario rule has a row in docs/SCENARIOS.md', () => {
	assert.ok(rules.length > 40, `read ${rules.length} rules`);
	assert.deepEqual(rules.filter((r) => !rows.includes(r)), []);
});

test('every rule row of docs/SCENARIOS.md names a rule of the kit', () => {
	assert.deepEqual(rows.filter((r) => !rules.includes(r)), []);
});

test('every event kind of the kit is listed in docs/SCENARIOS.md', () => {
	const kinds = [...read('tests/lua/scenario.lua').matchAll(/^function EVENTS\.(\w+)\(/gm)].map((m) => m[1]);
	assert.ok(kinds.length >= 14, `read ${kinds.length} event kinds`);
	const listed = (doc.match(/Each has `at` seconds and a `kind`: ([^\n]+)/) || [])[1] || '';
	assert.deepEqual(kinds.filter((k) => !listed.includes(`\`${k}\``)), []);
});
