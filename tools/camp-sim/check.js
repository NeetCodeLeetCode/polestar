#!/usr/bin/env node
// Checks the camp picks of our own guide (data/camp-order/*.json) in the camp sim, on seeds you choose, and writes
// one small results file. The sim is deterministic: the same commit and seeds give the same numbers on any computer.
//
//   node tools/camp-sim/check.js [--seeds 101-112] [--out camp-sim-results.json]
//
// Each picked step runs today's camps and the picks in 4 worlds (calm; jungle: a fight with a stranger every 90 s;
// busy: jungle plus other players; crowd: others kill near one camp of the pick once a minute, each camp in turn),
// at respawn 180, 300 and 420 s. Both arms run the shipped camp rules (tools/camp-sim/optimize.js RULES).
// Stranglethorn step 14 also runs the tiger camps 4 ways: today (east), the old east pick, all open and west only.
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const { execSync } = require('node:child_process');
const { run } = require('./sim');
const { buildCases } = require('./cases');
const { RULES } = require('./optimize');

const ROOT = path.join(__dirname, '..', '..');
const { RESPAWNS } = require('./model');

function arg(name, dflt) {
	const i = process.argv.indexOf(name);
	return i > 0 ? process.argv[i + 1] : dflt;
}
function seedsOf(text) {
	const [a, b] = text.split('-').map(Number);
	if (!(a > 0) || !((b || a) >= a)) throw new Error(`--seeds wants a range such as 101-112, not ${text}`);
	return Array.from({ length: (b || a) - a + 1 }, (_, i) => a + i);
}
const xy = (s) => `${+s.x},${+s.y}`;
const pct = (a, b) => +(((b - a) / a) * 100).toFixed(1);

// Mean step seconds over worlds x respawns x seeds, with `altOf(goal, spot)` deciding which spots are alternatives.
function mean(c, worlds, seeds, altOf) {
	const goals = c.goals.map((g) => ({ ...g, p_by: new Map(g.p_by), spots: g.spots.map((s) => ({ ...s, alt: altOf(g, s) })) }));
	let t = 0, n = 0;
	for (const w of worlds) for (const r of RESPAWNS) for (const s of seeds) {
		t += run({ ...c, ...w, respawn: r, goals }, 'dry', s * 1000 + 7, RULES).t;
		n++;
	}
	return Math.round(t / n);
}

function main() {
	const seeds = seedsOf(arg('--seeds', '101-112'));
	const out = arg('--out', 'camp-sim-results.json');
	const cases = buildCases();
	const steps = [];
	let today = 0, picked = 0;
	for (const f of fs.readdirSync(path.join(ROOT, 'data', 'camp-order')).filter((x) => x.endsWith('.json')).sort()) {
		const data = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'camp-order', f), 'utf8'));
		for (const step of [...new Set(data.goals.map((p) => p.step))]) {
			// The step's case where it has two goals or more, else its one goal's (tools/camp-sim/optimize.js units).
			const c = cases.find((x) => x.kind === 'step' && x.guide === data.guide && x.step === step)
				|| cases.find((x) => x.kind === 'goal' && x.guide === data.guide && x.step === step);
			if (!c) throw new Error(`${f}: no step case for step ${step}`);
			const picks = data.goals.filter((p) => p.step === step);
			const pickOf = (g) => picks.find((p) => p.t === g.t && p.quest === g.quest && p.oi === g.oi);
			const own = (g) => { const p = pickOf(g); return p && new Set(p.primary === 'all' ? g.spots.map(xy) : p.primary.map(([x, y]) => `${+x},${+y}`)); };
			const altToday = (g, s) => s.alt;
			const altPick = (g, s) => { const o = own(g); return o ? !o.has(xy(s)) : s.alt; };
			const crowdAt = c.goals.flatMap((g) => (own(g) ? g.spots.filter((s) => own(g).has(xy(s))) : []));
			const worlds = {
				calm: [{}],
				jungle: [{ aggro: 1 / 90 }],
				busy: [{ aggro: 1 / 90, others: 1 / 300 }],
				crowd: crowdAt.map((s) => ({ aggro: 1 / 90, crowd: { x: s.x, y: s.y, r: 200, rate: 1 / 60 } })),
			};
			const row = { guide: data.guide, step, goals: picks.map((p) => p.name), worlds: {} };
			for (const [name, ws] of Object.entries(worlds)) {
				const a = mean(c, ws, seeds, altToday), b = mean(c, ws, seeds, altPick);
				row.worlds[name] = { today: a, picks: b, change: pct(a, b) };
				today += a; picked += b;
			}
			steps.push(row);
			console.log(`${data.guide} step ${step}:`, Object.entries(row.worlds).map(([w, v]) => `${w} ${v.today} -> ${v.picks} (${v.change}%)`).join(', '));
		}
	}
	const tigers = tigerTable(cases, seeds);
	const result = {
		commit: (() => { try { return execSync('git rev-parse --short HEAD', { cwd: ROOT }).toString().trim(); } catch { return null; } })(),
		node: process.version,
		seeds: `${seeds[0]}-${seeds[seeds.length - 1]}`,
		respawns: RESPAWNS,
		steps,
		total: { today, picks: picked, change: pct(today, picked) },
		tigers,
	};
	fs.writeFileSync(out, JSON.stringify(result, null, 1) + '\n');
	console.log('all picked steps:', `${today} -> ${picked} (${result.total.change}%)`);
	console.log('wrote', out);
}

// Stranglethorn step 14: which tiger camps finish the step soonest, in 5 worlds (crowd east and crowd west apart).
function tigerTable(cases, seeds) {
	const c = cases.find((x) => x.kind === 'step' && x.guide === 'forever/horde/30-40/03-stranglethorn-vale' && x.step === 14);
	if (!c) return null;
	const tiger = (g) => g.t === 'kill' && g.quest === 186;
	const ways = {
		today: (s) => s.alt,
		oldEastPick: (s) => !(xy(s) === '45,15' || xy(s) === '46.4,12.8'),
		allOpen: () => false,
		westOnly: (s) => s.x > 40,
	};
	const worlds = {
		calm: {}, jungle: { aggro: 1 / 90 }, busy: { aggro: 1 / 90, others: 1 / 300 },
		crowdEast: { aggro: 1 / 90, crowd: { x: 45, y: 15, r: 250, rate: 1 / 60 } },
		crowdWest: { aggro: 1 / 90, crowd: { x: 30.2, y: 12, r: 250, rate: 1 / 60 } },
	};
	const table = {};
	for (const [w, wp] of Object.entries(worlds)) {
		table[w] = {};
		for (const [name, alt] of Object.entries(ways)) table[w][name] = mean(c, [wp], seeds, (g, s) => (tiger(g) ? alt(s) : s.alt));
	}
	console.log('tigers (step 14 seconds):', JSON.stringify(table));
	return table;
}

main();
