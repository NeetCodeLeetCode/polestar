'use strict';
// The guide order tool (tools/guide-order.js): for each leveling guide, the runs of plain steps whose written order
// walks farther than an order that keeps every quest rule, checked for every race and class that plays the guide.
// A run is kept for the races that all gain from it; a race that loses keeps the written order.

const { signature, guard, played, runsOf, precedence, variantsOf } = require('./steps');
const { best, cost, valid, WALK_SEC } = require('./search');

const TRAVEL = new Set(['fly', 'enter', 'die']);
const MIN_SAVE_SEC = 30; // a run is moved only when it saves this many seconds for the races it covers

// The place next to a run: the first step outward with a place, unless a flight, boat or death comes first (then the
// walk across it means nothing).
function neighbour(outward, key) {
	for (const s of outward) {
		if (s.goals.some((g) => TRAVEL.has(g.t))) return null;
		if (s[key]) return s[key];
	}
	return null;
}

// What a variant sees of one raw run: its steps, the places before and after, and the rules between them.
function viewOf(ref, guide, v, run) {
	const list = played(ref, guide, v.branch, v.cls);
	const first = list.findIndex((s) => s.idx === run.from);
	if (first < 0) return null;
	const steps = list.slice(first, first + (run.to - run.from + 1));
	if (steps.length !== run.to - run.from + 1 || steps[steps.length - 1].idx !== run.to) return null;
	return { steps, pre: neighbour(list.slice(0, first).reverse(), 'last'), post: neighbour(list.slice(first + steps.length), 'first'), need: precedence(steps) };
}

// The permutation's yards saved in a view (positive: shorter than the written order).
function saved(view, order) {
	const ident = view.steps.map((_, i) => i);
	return cost(ident, view.steps, view.pre, view.post) - cost(order, view.steps, view.pre, view.post);
}

// Entries for one run: [{ races, order (raw indexes), seconds }].
function entriesFor(ref, guide, variants, run) {
	const views = variants.map((v) => ({ v, view: viewOf(ref, guide, v, run) })).filter((x) => x.view);
	if (!views.length) return [];
	const races = [...new Set(views.map((x) => x.v.branch.race))];
	const candidates = new Map();
	for (const { view } of views) {
		const found = best(view.steps, view.need, view.pre, view.post);
		candidates.set(found.order.join(','), found.order);
	}
	// For every candidate: per race, the yards saved when every class of the race gains or stays level.
	const rows = [...candidates.values()].map((order) => {
		const perRace = new Map();
		for (const race of races) {
			const mine = views.filter((x) => x.v.branch.race === race);
			const gains = mine.map((x) => (valid(order, x.view.need) ? saved(x.view, order) : -Infinity));
			perRace.set(race, gains.every((g) => g >= -1) ? gains.reduce((s, g) => s + g, 0) / gains.length : null);
		}
		return { order, perRace };
	});
	const chosen = new Map(); // order key -> { order, races, yards }
	for (const race of races) {
		let top = null;
		for (const r of rows) {
			const g = r.perRace.get(race);
			if (g != null && (!top || g > top.g)) top = { r, g };
		}
		if (!top || top.g * WALK_SEC < MIN_SAVE_SEC) continue;
		const key = top.r.order.join(',');
		if (!chosen.has(key)) chosen.set(key, { order: top.r.order, races: [], yards: 0 });
		const c = chosen.get(key);
		c.races.push(race);
		c.yards += top.g;
	}
	return [...chosen.values()].map((c) => ({
		races: c.races.sort(),
		order: c.order.map((i) => run.from + i),
		seconds: Math.round((c.yards / c.races.length) * WALK_SEC),
	}));
}

// { [guideId]: { n, runs: [{ from, sig: [...], order: [...raw idx], races, seconds }] } } for the guides asked.
function analyse({ guides, ref, only }) {
	const out = {};
	for (const g of guides.values()) {
		if (g.category !== 'Leveling' || (only && !only(g))) continue;
		const variants = variantsOf(guides, g.id);
		if (!variants.length) continue;
		const runs = [];
		for (const run of runsOf(ref, g)) {
			for (const e of entriesFor(ref, g, variants, run)) {
				const sig = [];
				for (let i = run.from; i <= run.to; i++) sig.push(signature(g.steps[i - 1]));
				runs.push({ from: run.from, sig: guard(sig), order: e.order, races: e.races, seconds: e.seconds });
			}
		}
		if (runs.length) out[g.id] = { n: g.steps.length, title: g.title, runs };
	}
	return out;
}

module.exports = { analyse, entriesFor, viewOf, saved, MIN_SAVE_SEC };
