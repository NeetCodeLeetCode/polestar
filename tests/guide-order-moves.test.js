'use strict';
// The step-move search of the guide order sweep (tools/guide-order-sweep.js, tools/lib/guide-order/moves.js): a step
// moves across the steps it does not depend on, keeps every quest rule, and the committed step moves hold for the guides.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { candidates, viewOf, valid, cost } = require('../tools/lib/guide-order/moves');
const { shipped, MOVES } = require('../tools/lib/guide-order/verdicts');
const { variantsOf } = require('../tools/lib/guide-order/steps');
const { loadCompiled } = require('../tools/lib/guide-audit/compiled');
const fs = require('node:fs');

// One map, 2000 yards square: a point's percent is its place on it.
const ref = { frames: new Map([[1000, { map: 0, left: 1000, right: -1000, top: 1000, bottom: -1000 }]]) };
const at = (x, y) => ({ map: 1000, x, y });
const goal = (t, q, x, y, extra = {}) => ({ t, quest: q, ...at(x, y), ...extra });
const guideOf = (steps) => ({ id: 'g/start', category: 'Leveling', faction: 'Alliance', races: ['Human'], steps: steps.map((s) => (Array.isArray(s) ? { goals: s } : s)) });
const variants = [{ branch: { race: 'Human', faction: 'Alliance' }, cls: 'WARRIOR' }];
const found = (steps) => candidates(ref, guideOf(steps), variants);

// Step 1 stays first (the character arrives there); the far step 3 sits between two near ones.
const NEAR = [goal('accept', 1, 10, 10)];

test('a step moves across a step it does not depend on', () => {
	const r = found([NEAR, [goal('accept', 2, 11, 11)], [goal('accept', 3, 90, 90)], [goal('accept', 4, 12, 12)], [goal('accept', 5, 91, 91)]]);
	assert.ok(r.length >= 1);
	assert.ok(r.every((c) => c.seconds >= 20 && c.races.includes('Human')));
	assert.ok(r.some((c) => c.order.join() === '4,3' || c.order.join() === '4,5,3' || c.order.join() === '3,4'.split(',').reverse().join()));
});

test('steps that share a quest keep their written order', () => {
	const r = found([NEAR, [goal('accept', 2, 11, 11)], [goal('kill', 2, 90, 90)], [goal('turnin', 2, 12, 12)]]);
	assert.deepEqual(r, []);
});

test('a step does not move past a condition that reads its quest', () => {
	const cond = { when: [{ k: 'onquest', q: [7] }], goals: [goal('turnin', 7, 12, 12)] };
	// The far accept of quest 7 would walk less after the near steps, but the conditional hand-in reads quest 7.
	const r = found([NEAR, [goal('accept', 7, 90, 90)], [goal('accept', 8, 11, 11)], cond, [goal('accept', 9, 13, 13)]]);
	for (const c of r) {
		const where = (step) => (c.order.includes(step) ? c.from + c.order.indexOf(step) : step);
		assert.ok(where(2) < 4, `step 2 stays before the conditional step: ${JSON.stringify(c)}`);
	}
});

test('the first step stays first', () => {
	const view = viewOf(ref, guideOf([NEAR, [goal('accept', 2, 90, 90)], [goal('accept', 3, 11, 11)]]), variants[0].branch, 'WARRIOR');
	assert.equal(valid([1, 0, 2], view), false);
	assert.equal(valid([0, 2, 1], view), true);
	assert.ok(cost([0, 2, 1], view) < cost([0, 1, 2], view));
});

test('an escort step keeps its hand-in step right behind it', () => {
	// The escort walks the NPC to the hand-in: no other step may stand between them, and neither moves alone.
	const steps = [NEAR, [goal('accept', 2, 90, 90, { escort: true }), goal('complete', 2, 90, 90, { escort: true })], [goal('turnin', 2, 12, 12)], [goal('accept', 3, 91, 91)]];
	const view = viewOf(ref, guideOf(steps), variants[0].branch, 'WARRIOR');
	assert.equal(valid([0, 1, 2, 3], view), true);
	assert.equal(valid([0, 1, 3, 2], view), false);
	assert.equal(valid([0, 3, 1, 2], view), true);
	assert.deepEqual(found(steps).filter((c) => c.order.join() === '3,2'), []);
});

test('a step does not move behind a flight it was before', () => {
	const fly = [{ t: 'fly', location: 'Elsewhere' }];
	assert.deepEqual(found([NEAR, [goal('accept', 2, 11, 11)], fly, [goal('accept', 3, 12, 12)], [goal('accept', 4, 90, 90)]]), []);
});

test('the committed step moves are runs of their guide that the written steps still match', () => {
	const guides = loadCompiled();
	const { guides: moves } = JSON.parse(fs.readFileSync(MOVES, 'utf8'));
	assert.ok(Object.keys(moves).length > 0);
	const result = shipped({}, guides);
	for (const [id, m] of Object.entries(moves)) {
		const guide = guides.get(id);
		assert.ok(guide, `${id} is a guide`);
		for (const r of m.runs) {
			const sorted = [...r.order].sort((a, b) => a - b);
			assert.deepEqual(sorted, sorted.map((_, i) => r.from + i), `${id} step ${r.from}: the order is a permutation of its run`);
			assert.ok(r.from + r.order.length - 1 <= guide.steps.length);
			assert.ok(r.from > 1 || r.order[0] === 1, `${id}: step 1 stays first`);
		}
		assert.ok(m.replace || result[id], `${id} is written`);
	}
});

test('every committed step move keeps the quest rules for every race and class that plays it', () => {
	const guides = loadCompiled();
	const { loadRef } = require('../tools/lib/guide-audit/refdata');
	const real = loadRef();
	const { guides: moves } = JSON.parse(fs.readFileSync(MOVES, 'utf8'));
	for (const [id, m] of Object.entries(moves)) {
		const guide = guides.get(id);
		for (const r of m.runs) {
			let checked = 0;
			for (const { branch, cls } of variantsOf(guides, id)) {
				if (!r.races.includes(branch.race)) continue;
				const view = viewOf(real, guide, branch, cls);
				const pos = new Map(view.list.map((s, p) => [s.idx, p]));
				const full = view.list.map((_, p) => p);
				// the run as this variant plays it: its steps from the run, in the run's order
				const slots = view.list.filter((s) => s.idx >= r.from && s.idx < r.from + r.order.length).map((s) => s.idx);
				const want = r.order.filter((idx) => pos.has(idx));
				slots.forEach((idx, k) => { full[pos.get(idx)] = pos.get(want[k]); });
				assert.ok(valid(full, view), `${id} step ${r.from}, ${branch.race} ${cls}: the order breaks a rule`);
				checked++;
			}
			assert.ok(checked > 0, `${id} step ${r.from}: some variant plays it`);
		}
	}
});
