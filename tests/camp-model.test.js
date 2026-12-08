'use strict';
// The camp model (addon/HopHopQuest/Core/Course/CampModel.lua): the addon and the level sim price kills by camp size with it, and the camp sim reads
// its numbers (tools/camp-sim/model.js). A small camp costs more walk a kill; a typical or larger camp costs the level
// sim's own kill price; the player's recent kills there make the camp smaller. Needs luajit or lua5.1; skips without.
const test = require('node:test');
const assert = require('node:assert/strict');
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const { MODEL, read } = require('../tools/camp-sim/model');

const FILE = path.join(__dirname, '..', 'addon', 'HopHopQuest', 'Core', 'Course', 'CampModel.lua');
const lua = ['luajit', 'lua5.1'].find((b) => spawnSync(b, ['-e', 'io.write(_VERSION)'], { encoding: 'utf8' }).status === 0);

function price(calls) {
	const body = calls.map((c) => `print(CAMP_MODEL.${c})`).join('\n');
	const r = spawnSync(lua, ['-e', `CAMP_MODEL = dofile(${JSON.stringify(FILE)})\n${body}`], { encoding: 'utf8' });
	assert.equal(r.status, 0, r.stderr);
	return r.stdout.trim().split('\n').map(Number);
}

test('the camp sim reads the numbers the level sim prices with', () => {
	assert.deepEqual(MODEL, read(FILE));
	for (const k of ['respawn', 'contention', 'cluster', 'spacing', 'typical']) assert.ok(MODEL[k] > 0, k);
});

test('a small camp costs more a kill, a typical or larger one the kill price', { skip: lua ? false : 'no luajit or lua5.1' }, () => {
	const [one, four, typical, big, unknown] = price([
		'seconds(10, 1, 0, 15, 0.2)',
		'seconds(10, 4, 0, 15, 0.2)',
		`seconds(10, ${MODEL.typical}, 0, 15, 0.2)`,
		'seconds(10, 40, 0, 15, 0.2)',
		'seconds(10, 0, 0, 15, 0.2)',
	]);
	assert.ok(one > four && four > typical, `${one} > ${four} > ${typical}`);
	assert.equal(typical, 150);
	assert.equal(big, 150);
	assert.equal(unknown, 150);
});

test('the kills of the last respawn time make the camp smaller', { skip: lua ? false : 'no luajit or lua5.1' }, () => {
	const [fresh, worked] = price(['seconds(5, 14, 0, 15, 0.2)', 'seconds(5, 14, 10, 15, 0.2)']);
	assert.equal(fresh, 75);
	assert.ok(worked > fresh, `${worked} > ${fresh}`);
});

test('a camp is the spots within the cluster yards of the player, alternatives too', { skip: lua ? false : 'no luajit or lua5.1' }, () => {
	const c = MODEL.cluster;
	const [n] = price([`size({ { wx = 0, wy = 0, r = 30, n = 5 }, { wx = ${c + 20}, wy = 0, r = 30, n = 3, alt = true }, { wx = ${c + 100}, wy = 0, r = 10, n = 9 } }, 0, 0)`]);
	assert.equal(n, 8);
});
