'use strict';

// Every switch of the My features page has a row in docs/FORK-FLAGS.md. A new switch registers in
// addon/HopHopQuest/Core/ForkFlags.lua; this test says when its row in the doc is missing.

const fs = require('node:fs');
const path = require('node:path');
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

test('every fork switch is named in docs/FORK-FLAGS.md', () => {
	const [ids] = runAddon({
		stubs: ['stub_world.lua'],
		addons: ['HopHopQuest'],
		login: true,
		script: `local out = {}
for _, s in ipairs(HopHopQuest.Fork.List()) do out[#out + 1] = s.id end
emit(out)`,
	}).emitted;
	const doc = fs.readFileSync(path.join(__dirname, '..', 'docs', 'FORK-FLAGS.md'), 'utf8');
	const missing = ids.filter((id) => !new RegExp(`\\b${id}\\b`).test(doc));
	assert.ok(ids.length > 40, 'the registry lists the switches');
	assert.deepEqual(missing, [], `add a row to the table of docs/FORK-FLAGS.md for: ${missing.join(', ')}`);
});
