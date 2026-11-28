'use strict';
// The cheapest order of a run of steps that keeps every precedence: a local search (moves of one to three steps)
// from the written order and from a few kicked copies of it. The cost is the straight-line walk through the run,
// into its first step from the place before it and out of its last step to the place after it.

const { yards } = require('../guide-audit/geo');

const JUMP = 6000;       // farther than this is a flight, a boat or a teleport, not a walk
const WALK_SEC = 1.3 / 7; // seconds a yard costs: 7 yd/s and the 1.3 detour factor of Forge's walks

const leg = (a, b) => {
	if (!a || !b) return 0;
	const d = yards(a, b);
	return Number.isFinite(d) && d < JUMP ? d : 0;
};

// Yards of an order (indexes into `steps`), with the places before and after the run.
function cost(order, steps, pre, post) {
	let c = leg(pre, steps[order[0]].first) + leg(steps[order[order.length - 1]].last, post);
	for (let i = 0; i + 1 < order.length; i++) c += leg(steps[order[i]].last, steps[order[i + 1]].first);
	return c;
}

function valid(order, need) {
	const pos = new Map(order.map((p, i) => [p, i]));
	for (let i = 0; i < order.length; i++) for (const n of need[order[i]]) if (pos.get(n) > i) return false;
	return true;
}

function climb(start, steps, need, pre, post) {
	let order = start.slice(), best = cost(order, steps, pre, post);
	const n = order.length;
	for (let pass = 0; pass < 40; pass++) {
		let gain = false;
		for (let len = 1; len <= 3; len++) for (let i = 0; i + len <= n; i++) for (let j = 0; j <= n - len; j++) {
			if (j === i) continue;
			const seg = order.slice(i, i + len), rest = order.slice(0, i).concat(order.slice(i + len));
			const cand = rest.slice(0, j).concat(seg, rest.slice(j));
			const c = cost(cand, steps, pre, post);
			if (c < best - 1 && valid(cand, need)) { order = cand; best = c; gain = true; }
		}
		if (!gain) break;
	}
	return { order, yd: best };
}

// A small seeded generator, so a run of the tool repeats.
function rng(seed) {
	let s = seed >>> 0 || 1;
	return () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 4294967296);
}

// The best order found: { order, yd }. `kicks` perturbed starts besides the written order.
function best(steps, need, pre, post, kicks = 24, seed = 7) {
	const n = steps.length, ident = steps.map((_, i) => i);
	let top = climb(ident, steps, need, pre, post);
	const rand = rng(seed);
	for (let k = 0; k < kicks; k++) {
		let order = top.order.slice();
		for (let m = 0; m < 3; m++) {
			const i = Math.floor(rand() * n), j = Math.floor(rand() * n), x = order.splice(i, 1)[0];
			order.splice(j, 0, x);
			if (!valid(order, need)) order = top.order.slice();
		}
		const r = climb(order, steps, need, pre, post);
		if (r.yd < top.yd - 1) top = r;
	}
	return top;
}

module.exports = { JUMP, WALK_SEC, cost, valid, best };
