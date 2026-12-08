'use strict';
// tools/camp-order.js: the Lua data matches data/camp-order, and every pick names a real goal and spots of it.
const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const { build, render, sig } = require('../tools/camp-order');
const { loadCompiled } = require('../tools/lib/guide-audit/compiled');

test('Core/CampOrderData.lua is what the tool writes', () => {
	const text = render(build(loadCompiled()));
	assert.strictEqual(fs.readFileSync(path.join(__dirname, '..', 'addon', 'HopHopQuest', 'Core', 'CampOrderData.lua'), 'utf8'), text);
});

test('the guard hash is the one Core/CampOrder.lua computes', () => {
	assert.strictEqual(sig(''), 7);
	assert.strictEqual(sig('a'), (7 * 31 + 97) % 2147483647);
});
