'use strict';
// The credits page (Core/Credits.lua, generated upstream) lists nobody of the exclude list in data/credits.json. An
// upstream merge brings the maintainer's file, which does not know the fork's list: this test then names who to remove.
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const { listed } = require('../tools/fork/credits-exclude.js');

const ROOT = path.join(__dirname, '..');
const read = (file) => fs.readFileSync(path.join(ROOT, file), 'utf8');

test('the credits page lists nobody of the exclude list', () => {
	const exclude = JSON.parse(read('data/credits.json')).exclude;
	assert.ok(exclude.length > 0, 'the exclude list is read');
	assert.deepEqual(listed(read('addon/HopHopQuest/Core/Credits.lua'), exclude), []);
});

test('the check finds a listed name in a row and in a plain list, whatever the case', () => {
	const lua = 'supporters = { "Ana", "ben" }, contributors = { { name = "Cy", prs = 2 } }';
	assert.deepEqual(listed(lua, ['Ben', 'cy', 'Dee']), ['Ben', 'cy']);
});

test('the play zip script runs the same check', () => {
	assert.match(read('tools/fork/build-zip.sh'), /credits-exclude\.js/);
});
