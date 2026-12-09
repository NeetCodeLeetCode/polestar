'use strict';
// The guide order tool (tools/guide-order.js, tools/lib/guide-order/): the runs it moves on made-up guides, the
// quest rules it keeps, and the committed Lua data (addon/HopHopQuest/Core/GuideOrderData.lua) held to the guides.

const fs = require('node:fs');
const path = require('node:path');
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { analyse, MIN_SAVE_SEC } = require('../tools/lib/guide-order');
const { guard, signature } = require('../tools/lib/guide-order/steps');
const { lua } = require('../tools/lib/guide-order/render');
const { loadRef } = require('../tools/lib/guide-audit/refdata');
const { shipped } = require('../tools/lib/guide-order/verdicts');
const { loadCompiled } = require('../tools/lib/guide-audit/compiled');

// One map, 2000 yards square: a point's percent is its place on it.
const ref = { frames: new Map([[1000, { map: 0, left: 1000, right: -1000, top: 1000, bottom: -1000 }]]) };
const at = (x, y, extra = {}) => ({ map: 1000, x, y, ...extra });
const kill = (x, y, quest) => ({ t: 'kill', quest, ...at(x, y) });
const guideOf = (steps) => new Map([['g/start', { id: 'g/start', title: 'G', category: 'Leveling', faction: 'Alliance', races: ['Human'], steps: steps.map((goals) => ({ goals })) }]]);
const runs = (steps) => (analyse({ guides: guideOf(steps), ref })['g/start'] || { runs: [] }).runs;

test('a far step between two near steps moves to the end of the run', () => {
	const r = runs([[kill(10, 10)], [kill(90, 90)], [kill(12, 12)]]);
	assert.equal(r.length, 1);
	assert.deepEqual(r[0].order, [1, 3, 2]);
	assert.deepEqual(r[0].races, ['Human']);
	assert.ok(r[0].seconds >= MIN_SAVE_SEC);
});

test('a quest keeps its accept before its work and its hand-in', () => {
	const goalOf = (t, x, y, q) => ({ t, quest: q, ...at(x, y) });
	// A chain of three steps: the far work step stays between its accept and its hand-in.
	assert.deepEqual(runs([[goalOf('accept', 10, 10, 5)], [goalOf('kill', 90, 90, 5)], [goalOf('turnin', 12, 12, 5)]]), []);
});

test('a run that saves little stays as written', () => {
	assert.deepEqual(runs([[kill(10, 10)], [kill(11, 11)], [kill(12, 12)]]), []);
});

test('a flight ends a run and the walk across it counts for nothing', () => {
	const fly = [{ t: 'fly', location: 'Somewhere' }];
	assert.deepEqual(runs([[kill(10, 10)], [kill(90, 90)], fly, [kill(12, 12)]]), []);
});

test('a step for one race or class stays where it is written', () => {
	const only = [{ t: 'kill', ...at(90, 90), only: { races: ['Human'] } }];
	assert.deepEqual(runs([[kill(10, 10)], only, [kill(12, 12)]]), []);
});

test('the guard hashes the signatures the way the addon does', () => {
	const sig = signature({ goals: [{ t: 'kill', quest: 258 }, { t: 'turnin', npc: 7 }, { t: 'note' }] });
	assert.equal(sig, 'kill258,turnin7,note');
	assert.equal(guard(['a']), (7 * 31 + 97) % 2147483647);
	assert.equal(guard(['a', 'b']), ((((7 * 31 + 97) * 31 + 124) * 31) + 98) % 2147483647);
});

test('the committed data is what the tool writes for the shipped guides', () => {
	const file = path.join(__dirname, '..', 'addon', 'HopHopQuest', 'Core', 'GuideOrderData.lua');
	const guides = loadCompiled();
	const fresh = lua(shipped(analyse({ guides, ref: loadRef() }), guides));
	assert.equal(fs.readFileSync(file, 'utf8'), fresh, 'run `node tools/guide-order.js --lua addon/HopHopQuest/Core/GuideOrderData.lua`');
});
