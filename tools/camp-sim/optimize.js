#!/usr/bin/env node
// Picks each guide step's camps in the camp sim, for every guide: which spots of each kill or loot goal stay its
// primary camps (the rest become alternatives, Core/CampOrder.lua). Per goal it tries today's camps, every spot open,
// the alternatives alone, the dense camps (spawns within MODEL.cluster yd, 150, at least half the goal's best) and the two densest.
// A step's mix is chosen on train seeds 1-4 (respawn 300), confirmed on seeds 51-54 (respawn 180 and 420), and tested
// on fresh seeds 201-216 at respawn 180, 300 and 420. Worlds: calm, jungle, busy, a crowd at today's densest camp and
// a crowd at the pick's densest camp. A pick ships only when the test gains at least 2 percent in total and no world
// is over 2 percent slower. The camp release (Own.campRelease) and the worn-camp hop limit run in both arms.
//
//   node tools/camp-sim/optimize.js [--part 0 --parts 1] [--guide <substring>] [--out camp-picks.json]
'use strict';
const fs = require('node:fs');
const { run } = require('./sim');
const { buildCases } = require('./cases');

const { MODEL, RESPAWNS } = require('./model');

const RULES = { sight: MODEL.cluster, mode: 'local', min: 120, yards: 0, noalt: 1, guard: 0, hop: 400, anyProg: 1, worn: 1, wornNear: 400, hold: 30 };
const TRAIN = [1, 2, 3, 4], VALID = [51, 52, 53, 54], TEST = Array.from({ length: 16 }, (_, i) => 201 + i);
const GAIN = 0.97, SHIP = 0.98, WORST = 1.02, MAX_MIXES = 48;

const arg = (name, dflt) => { const i = process.argv.indexOf(name); return i > 0 ? process.argv[i + 1] : dflt; };
const yd = (c, a, b) => Math.hypot(((a.x - b.x) / 100) * c.W, ((a.y - b.y) / 100) * c.H);
const n150 = (c, g, s) => { const npcs = new Set([...g.p_by.keys()]); return c.world.filter((m) => npcs.has(m.npc) && yd(c, m, s) <= s.r + MODEL.cluster).length; };
const key = (set) => [...set].sort((a, b) => a - b).join(',');

// The sets of spot indexes a goal may keep as its camps: null is today's.
function options(c, g) {
	const today = new Set(g.spots.map((s, i) => (s.alt ? -1 : i)).filter((i) => i >= 0));
	const dens = g.spots.map((s, i) => ({ i, n: n150(c, g, s) })).sort((a, b) => b.n - a.n);
	const max = dens[0].n;
	const out = [{ name: 'today', set: null }];
	const seen = new Set([key(today)]);
	const add = (name, set) => { if (set.size && !seen.has(key(set))) { seen.add(key(set)); out.push({ name, set }); } };
	if (g.spots.some((s) => s.alt)) {
		add('all', new Set(g.spots.map((_, i) => i)));
		add('altOnly', new Set(g.spots.map((s, i) => (s.alt ? i : -1)).filter((i) => i >= 0)));
	}
	if (max > 0) add('dense', new Set(dens.filter((d) => d.n >= 0.5 * max).map((d) => d.i)));
	if (dens.length > 2) add('top2', new Set(dens.slice(0, 2).map((d) => d.i)));
	return { out, dens };
}

function goalsOf(c, opts, mix) {
	return c.goals.map((g, k) => {
		const set = opts[k].out[mix[k]].set;
		return { ...g, p_by: new Map(g.p_by), spots: set ? g.spots.map((s, i) => ({ ...s, alt: !set.has(i) })) : g.spots };
	});
}

function play(c, goals, worlds, seeds, resp) {
	const per = {};
	let all = 0, n = 0;
	for (const [w, wp] of Object.entries(worlds)) {
		let t = 0, k = 0;
		for (const r of resp) for (const s of seeds) { t += run({ ...c, ...wp, respawn: r, goals }, 'dry', s * 1000 + 7, RULES).t; k++; }
		per[w] = t / k; all += t; n += k;
	}
	return { mean: all / n, per };
}

function worldsFor(c, opts, mix) {
	const crowd = (s) => ({ aggro: 1 / 90, crowd: { x: s.x, y: s.y, r: 200, rate: 1 / 60 } });
	const g0 = c.goals[0], d0 = opts[0].dens;
	const todayTop = d0.find((d) => !g0.spots[d.i].alt) || d0[0];
	const w = { calm: {}, jungle: { aggro: 1 / 90 }, busy: { aggro: 1 / 90, others: 1 / 300 }, crowdToday: crowd(g0.spots[todayTop.i]) };
	if (mix) {
		const k = mix.findIndex((j) => j > 0);
		if (k >= 0) {
			const set = opts[k].out[mix[k]].set;
			const top = opts[k].dens.find((d) => set.has(d.i));
			w.crowdPick = crowd(c.goals[k].spots[top.i]);
		}
	}
	return w;
}

function mixesOf(opts) {
	let mixes = [[]];
	for (const o of opts) mixes = mixes.flatMap((m) => o.out.map((_, j) => [...m, j]));
	return mixes;
}

function optimize(c) {
	const opts = c.goals.map((g) => options(c, g));
	if (!opts.some((o) => o.out.length > 1)) return null;
	const zero = c.goals.map(() => 0);
	let mixes = mixesOf(opts);
	const trainW = worldsFor(c, opts, null);
	const train = (m) => play(c, goalsOf(c, opts, m), trainW, TRAIN, [MODEL.respawn]).mean;
	const t0 = train(zero);
	if (mixes.length > MAX_MIXES) {
		// Coordinate search: each goal's best option with the others at today, then their union.
		const best = zero.slice();
		opts.forEach((o, k) => { let bt = t0; o.out.forEach((_, j) => { if (!j) return; const m = zero.slice(); m[k] = j; const t = train(m); if (t < bt) { bt = t; best[k] = j; } }); });
		mixes = [best];
	}
	const ranked = mixes.filter((m) => m.some((j) => j)).map((m) => [m, train(m)]).sort((a, b) => a[1] - b[1]);
	let pick = null;
	for (const [m, t] of ranked.slice(0, 3)) {
		if (!(t < t0 * GAIN)) break;
		const vw = worldsFor(c, opts, m);
		if (play(c, goalsOf(c, opts, m), vw, VALID, [RESPAWNS[0], RESPAWNS[2]]).mean < play(c, goalsOf(c, opts, zero), vw, VALID, [RESPAWNS[0], RESPAWNS[2]]).mean * GAIN) { pick = m; break; }
	}
	const row = { guide: c.guide, step: c.step, kind: c.kind, goals: c.goals.map((g) => g.name) };
	if (!pick) return { ...row, verdict: 'none', train: Math.round(t0) };
	const tw = worldsFor(c, opts, pick);
	const a = play(c, goalsOf(c, opts, zero), tw, TEST, RESPAWNS), b = play(c, goalsOf(c, opts, pick), tw, TEST, RESPAWNS);
	const worst = Math.max(...Object.keys(a.per).map((w) => b.per[w] / a.per[w]));
	const ship = b.mean < a.mean * SHIP && worst <= WORST;
	return {
		...row,
		verdict: ship ? 'ship' : 'lost at test',
		picks: c.goals.map((g, k) => {
			const o = opts[k].out[pick[k]];
			return { name: g.name, t: g.t, quest: g.quest, oi: g.oi, option: o.name, primary: o.set ? [...o.set].sort((x, y) => x - y).map((i) => [g.spots[i].x, g.spots[i].y]) : null, all: o.name === 'all' };
		}),
		test: { today: Math.round(a.mean), picks: Math.round(b.mean), change: +(((b.mean - a.mean) / a.mean) * 100).toFixed(1), worst: +((worst - 1) * 100).toFixed(1),
			worlds: Object.fromEntries(Object.keys(a.per).map((w) => [w, [Math.round(a.per[w]), Math.round(b.per[w])]])) },
	};
}

// The unit is a step: its step case where it has two goals or more, else its one goal's case.
function units(cases, want) {
	const steps = new Set(cases.filter((c) => c.kind === 'step').map((c) => `${c.guide}#${c.step}`));
	return cases.filter((c) => (!want || c.guide.includes(want)) && (c.kind === 'step' || !steps.has(`${c.guide}#${c.step}`)));
}

if (require.main === module) {
	const part = +arg('--part', 0), parts = +arg('--parts', 1), out = arg('--out', 'camp-picks.json');
	const rows = [];
	units(buildCases(), arg('--guide', '')).forEach((c, i) => {
		if (i % parts !== part) return;
		const r = optimize(c);
		if (!r) return;
		rows.push(r);
		if (r.verdict !== 'none') console.log(r.verdict.padEnd(13), `${r.guide}#${r.step}`, r.test.today, '->', r.test.picks, `${r.test.change}%`, 'worst world', `${r.test.worst}%`);
	});
	fs.writeFileSync(out, JSON.stringify(rows, null, 1) + '\n');
	console.log('units', rows.length, 'ship', rows.filter((r) => r.verdict === 'ship').length, 'lost at test', rows.filter((r) => r.verdict === 'lost at test').length);
}
module.exports = { optimize, units, options, RULES };
