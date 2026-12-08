'use strict';
// The step-move search of the guide order tool: for a whole leveling guide, the cheapest order of its movable steps,
// where a step may move across the steps it does not depend on (a flight, a conditional step, a hand-in elsewhere),
// not only inside a run of plain steps (search.js). Two steps that share a quest, an item or a condition keep their
// order, so a move never breaks a quest rule. Only the order changes; the steps are the guide's own.
//
// The cost is an estimate that ranks candidates: the straight-line walk between the places of consecutive steps,
// capped by the cost of a flight for a long leg. The scenario simulator (engine-guide-order-sweep.rs) prices the
// candidates for real, with the addon's own route planner.

const { yards } = require('../guide-audit/geo');
const { played, signature, guard, common } = require('./steps');

const WALK_SEC = 1.3 / 7; // seconds a yard costs: 7 yd/s and the 1.3 detour factor of Forge's walks
const WINDOW = 45;        // steps a step may move from where the guide writes it
const MAX_LEG = 2600;     // yards: a moved step must sit this close to the steps next to it
const BREAK = new Set(['fly', 'enter', 'die']); // after these steps the character is somewhere the guide does not say

// Seconds of a leg of `d` yards: a walk, or a flight for a long way.
const legSec = (d) => (d <= 0 ? 0 : Math.min(d * WALK_SEC, 100 + d / 20));

// The keys a step holds: quests and items its goals touch, and those its condition reads. Two steps that share a key
// keep their written order.
function keysOf(step, goals) {
	const keys = new Set();
	const quest = (q) => { if (q != null) keys.add(`q${q}`); };
	for (const g of goals) {
		quest(g.quest);
		if (g.item != null) keys.add(`i${g.item}`);
		for (const p of [].concat(g.pre || [], g.preAll || [])) quest(p);
	}
	for (const c of step.when || []) {
		for (const q of [].concat(c.q == null ? [] : c.q)) quest(q);
		if (c.item != null) keys.add(`i${c.item}`);
	}
	return keys;
}

// The steps one race and class plays, with what the search needs: { idx, first, last, movable, brk, level, accept, keys }.
function viewOf(ref, guide, branch, cls) {
	const steps = played(ref, guide, branch, cls);
	// The first step stays first: the character arrives there from the guide before (and the simulator starts there).
	const firstIdx = steps.length ? steps[0].idx : -1;
	const list = steps.map((d) => {
		const raw = guide.steps[d.idx - 1];
		const goals = d.goals;
		const brk = goals.some((g) => BREAK.has(g.t));
		return {
			idx: d.idx,
			first: d.first,
			last: brk ? null : d.last,
			// A step moves only when every race plays it as written and it is a quest step with a place.
			movable: common(raw) && !d.wall && d.idx !== firstIdx && !!d.first && goals.every((g) => g.t !== 'goto') && goals.some((g) => g.quest != null),
			brk,
			level: goals.some((g) => g.t === 'level'),
			accept: goals.some((g) => g.t === 'accept'),
			keys: keysOf(raw, goals),
			sig: signature({ goals: raw.goals }),
			goals,
		};
	});
	// An escort walks the NPC to the place where the quest is handed in: the step that hands it in follows the escort
	// step at once. The place where the escort ends is not on the escort step, so the cost cannot see it.
	const glue = list.map(() => -1);
	list.forEach((s, p) => {
		const quests = s.goals.filter((g) => g.escort && g.quest != null).map((g) => g.quest);
		if (!quests.length) return;
		const next = list[p + 1];
		if (next && next.goals.some((g) => g.t === 'turnin' && quests.includes(g.quest))) glue[p] = p + 1;
		else s.movable = false;
	});
	// need[p]: positions before p that share a key with p (they stay before it).
	const need = list.map(() => []);
	for (let b = 0; b < list.length; b++) for (let a = 0; a < b; a++) {
		for (const k of list[b].keys) if (list[a].keys.has(k)) { need[b].push(a); break; }
	}
	return { list, need, glue };
}

// The seconds of an order (positions into view.list). A step entered from a new neighbour must be entered from a
// known place, not too far away: a step moved behind a flight, or far from the steps next to it, is not a move.
function cost(order, view) {
	const { list } = view;
	let pos = null, c = 0, prev = -2;
	for (const p of order) {
		const s = list[p];
		const moved = p !== prev + 1;
		if (s.first) {
			if (pos) {
				const d = yards(pos, s.first);
				if (moved && !(d <= MAX_LEG)) return Infinity;
				c += legSec(Number.isFinite(d) ? d : 0);
			} else if (moved && prev !== -2) return Infinity;
		}
		if (s.brk) pos = null;
		else if (s.last) pos = s.last;
		prev = p;
	}
	return c;
}

// An order keeps the rules: key-sharing steps in written order, no step more than WINDOW from home, and an accept
// does not cross a level gate.
function valid(order, view) {
	const at = new Array(order.length);
	order.forEach((p, i) => { at[p] = i; });
	const { list, need, glue } = view;
	if (order[0] !== 0) return false;
	for (let p = 0; p < glue.length; p++) if (glue[p] >= 0 && at[glue[p]] !== at[p] + 1) return false;
	for (let i = 0; i < order.length; i++) {
		const p = order[i];
		if (Math.abs(i - p) > WINDOW) return false;
		for (const n of need[p]) if (at[n] > i) return false;
		if (at[p] !== p && list[p].accept) {
			const lo = Math.min(p, i), hi = Math.max(p, i);
			for (let k = lo; k <= hi; k++) if (list[k].level) return false;
		}
	}
	return true;
}

// The best order found by moving one to three movable steps (in a row) anywhere, from the written order and a few
// kicked copies. Returns { order, sec }.
function climb(start, view) {
	let order = start.slice(), best = cost(order, view);
	const n = order.length;
	const free = (i, len) => { for (let k = i; k < i + len; k++) if (!view.list[order[k]].movable) return false; return true; };
	for (let pass = 0; pass < 30; pass++) {
		let gain = false;
		for (let len = 1; len <= 3; len++) for (let i = 0; i + len <= n; i++) {
			if (!free(i, len)) continue;
			for (let j = Math.max(0, i - WINDOW); j <= Math.min(n - len, i + WINDOW); j++) {
				if (j === i) continue;
				const seg = order.slice(i, i + len), rest = order.slice(0, i).concat(order.slice(i + len));
				const cand = rest.slice(0, j).concat(seg, rest.slice(j));
				const c = cost(cand, view);
				if (c < best - 1 && valid(cand, view)) { order = cand; best = c; gain = true; break; }
			}
		}
		if (!gain) break;
	}
	return { order, sec: best };
}

function rng(seed) {
	let s = seed >>> 0 || 1;
	return () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 4294967296);
}

function best(view, kicks = 12, seed = 11) {
	const ident = view.list.map((_, i) => i);
	let top = climb(ident, view);
	const rand = rng(seed);
	const movable = ident.filter((p) => view.list[p].movable);
	for (let k = 0; k < kicks && movable.length; k++) {
		let order = top.order.slice();
		for (let m = 0; m < 3; m++) {
			const x = movable[Math.floor(rand() * movable.length)];
			const i = order.indexOf(x), j = Math.max(0, Math.min(order.length - 1, i + Math.round((rand() - 0.5) * 30)));
			const trial = order.slice();
			trial.splice(i, 1);
			trial.splice(j, 0, x);
			if (valid(trial, view)) order = trial;
		}
		const r = climb(order, view);
		if (r.sec < top.sec - 1) top = r;
	}
	return top;
}

// Every single move (one to three steps in a row, to anywhere near) that shortens the written order by `minSave`
// seconds or more: [{ order, sec }]. A move whose new neighbours lie farther than MAX_LEG is not tried.
function elementary(view, minSave) {
	const ident = view.list.map((_, p) => p), n = ident.length;
	const base = cost(ident, view);
	const out = [];
	for (let len = 1; len <= 3; len++) for (let i = 1; i + len <= n; i++) {
		let ok = true;
		for (let k = i; k < i + len; k++) if (!view.list[k].movable) { ok = false; break; }
		if (!ok) continue;
		const head = view.list[i].first;
		for (let j = Math.max(1, i - WINDOW); j <= Math.min(n - len, i + WINDOW); j++) {
			if (j === i) continue;
			const rest = ident.slice(0, i).concat(ident.slice(i + len));
			const before = j > 0 ? view.list[rest[j - 1]] : null;
			if (before && before.last && head && !(yards(before.last, head) <= MAX_LEG)) continue;
			const cand = rest.slice(0, j).concat(ident.slice(i, i + len), rest.slice(j));
			if (!valid(cand, view)) continue;
			const sec = cost(cand, view);
			if (base - sec >= minSave) out.push({ order: cand, sec, gain: base - sec });
		}
	}
	return out;
}

// The irreducible blocks of a permutation of positions: [{ from, to }] (positions, inclusive) where the order is not
// the written one, each a run that maps onto itself.
function blocksOf(order) {
	const out = [];
	let start = 0, max = -1;
	for (let i = 0; i < order.length; i++) {
		max = Math.max(max, order[i]);
		if (max === i) {
			const moved = order.slice(start, i + 1).some((p, k) => p !== start + k);
			if (moved) out.push({ from: start, to: i });
			start = i + 1;
		}
	}
	return out;
}

// The order that applies only the block (positions from..to of `order`) to the written order.
function onlyBlock(n, order, b) {
	const out = [];
	for (let i = 0; i < n; i++) out.push(i >= b.from && i <= b.to ? order[i] : i);
	return out;
}

// The views of a guide: one per distinct played step list, each with the races and classes that play it.
function viewsOf(ref, guide, variants) {
	const byKey = new Map();
	for (const { branch, cls } of variants) {
		const view = viewOf(ref, guide, branch, cls);
		const key = view.list.map((s) => `${s.idx}:${s.sig}:${s.first ? `${Math.round(s.first.x)},${Math.round(s.first.y)}` : ''}`).join('|');
		if (!byKey.has(key)) byKey.set(key, { view, who: [] });
		byKey.get(key).who.push({ race: branch.race, cls });
	}
	return [...byKey.values()];
}

// The gain in seconds of a raw-index order (the guide's steps, 1-based) in a view: positive is shorter. null when the
// view cannot play the order.
function gainIn(view, rawOrder) {
	const pos = new Map(view.list.map((s, p) => [s.idx, p]));
	const order = [];
	for (const idx of rawOrder) if (pos.has(idx)) order.push(pos.get(idx));
	if (order.length !== view.list.length || !valid(order, view)) return null;
	const ident = view.list.map((_, p) => p);
	const was = cost(ident, view), now = cost(order, view);
	if (!Number.isFinite(was) || !Number.isFinite(now)) return null;
	return was - now;
}

// Candidates for one guide: [{ from, order (raw, 1-based: the steps of the run from..from+n-1 in the new order),
// races, seconds, sig }]. `variants` are the races and classes that play it (variantsOf in steps.js).
function candidates(ref, guide, variants, minSave = 20) {
	const views = viewsOf(ref, guide, variants);
	const n = guide.steps.length;
	const found = new Map(); // key -> { from, to, full } (full: the guide's raw order with only this block moved)
	const keep = (view, order, kind) => {
		const idxs = view.list.map((s) => s.idx);
		for (const b of blocksOf(order)) {
			const full = Array.from({ length: n }, (_, i) => i + 1);
			for (let k = b.from; k <= b.to; k++) full[idxs[k] - 1] = idxs[order[k]];
			const from = idxs[b.from], to = idxs[b.to];
			const key = `${from}:${full.slice(from - 1, to).join(',')}`;
			if (!found.has(key)) found.set(key, { from, to, full, kind });
		}
	};
	for (const { view } of views) {
		keep(view, best(view).order, 'block');
		for (const m of elementary(view, minSave)) keep(view, m.order, 'single');
	}
	const out = [];
	for (const { from, to, full, kind } of found.values()) {
		const perRace = new Map();
		for (const { view, who } of views) {
			const g = gainIn(view, full);
			for (const { race } of who) {
				if (!perRace.has(race)) perRace.set(race, []);
				perRace.get(race).push(g);
			}
		}
		const races = [];
		let total = 0;
		for (const [race, gains] of perRace) {
			if (gains.some((g) => g == null || g < -1)) continue;
			const mean = gains.reduce((s, g) => s + g, 0) / gains.length;
			if (mean >= minSave) { races.push(race); total += mean; }
		}
		if (!races.length) continue;
		const order = full.slice(from - 1, to);
		out.push({
			from,
			order,
			races: races.sort(),
			seconds: Math.round(total / races.length),
			sig: guard(order.map((_, k) => signature(guide.steps[from - 1 + k]))),
			kind,
		});
	}
	return out;
}

module.exports = { viewOf, viewsOf, cost, valid, best, blocksOf, onlyBlock, candidates, gainIn, WINDOW, MAX_LEG, WALK_SEC };
