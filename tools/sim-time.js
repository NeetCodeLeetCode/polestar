#!/usr/bin/env node
// Where the time of simulated runs goes: the buckets of tests/lua/arrow_player.lua (m.buckets), summed over the runs
// of a scenario campaign (engine_scenarios::campaign, SCENARIO_OUT), per arm (D: the guide's order, F: Fastest XP).
//
//   node tools/sim-time.js runs.jsonl [more.jsonl ...] [--by name] [--md out.md]
//
// Every second of a run is in one bucket, so the shares add up to 100%. "Back" is an overlay of the walking: legs
// that go back to a place the player did a goal at and then left. docs/SIM-TIME.md explains the buckets.
'use strict';
const fs = require('fs');

const GROUPS = [
	['Walking', (b) => b.startsWith('walk.')],
	['Quest work (kills, loot, use)', (b) => b === 'work'],
	['Slow-list extra', (b) => b === 'work.slow'],
	['Level gates (grind at a level step)', (b) => b === 'gate'],
	['Nothing to do (grind until a quest opens)', (b) => b === 'wait'],
	['Talking (accept, hand in)', (b) => b.startsWith('talk.')],
	['Vendors, trainers, inns, flight masters', (b) => b.startsWith('service.')],
	['Flights, boats, Hearthstone', (b) => b === 'flight' || b === 'boat' || b === 'hearth' || b === 'jump' || b === 'travel.act'],
	['Waiting for the Hearthstone', (b) => b === 'wait.hearth'],
	['Deathskips', (b) => b === 'deathskip'],
	['Events (deaths, detours, away)', (b) => b.startsWith('event.')],
	['Engine ticks and check-offs', (b) => b === 'engine'],
];

function groupOf(bucket) {
	for (const [name, test] of GROUPS) if (test(bucket)) return name;
	return 'Other';
}

function read(files) {
	const rows = [];
	for (const f of files) {
		for (const line of fs.readFileSync(f, 'utf8').split('\n')) {
			if (line.trim()) rows.push(JSON.parse(line));
		}
	}
	return rows;
}

function add(map, k, v) {
	map.set(k, (map.get(k) || 0) + v);
}

function pct(n, d) {
	return d > 0 ? `${((100 * n) / d).toFixed(1)}%` : '-';
}

function hours(s) {
	return (s / 3600).toFixed(2);
}

// Sums of one set of runs: total seconds, per bucket, per group, the back overlay.
function sums(rows) {
	const out = { runs: rows.length, seconds: 0, buckets: new Map(), groups: new Map(), back: 0, backBy: new Map(), legs: 0, backLegs: 0, xp: 0, legHist: new Map(), backHist: new Map(), passes: 0, passBack: 0, passBackLegs: 0, passedNever: 0, passesBy: new Map(), passBackBy: new Map() };
	for (const r of rows) {
		const b = r.buckets || {};
		let total = 0;
		for (const [k, v] of Object.entries(b)) {
			add(out.buckets, k, v);
			add(out.groups, groupOf(k), v);
			total += v;
		}
		out.seconds += total;
		out.back += r.back || 0;
		for (const [k, v] of Object.entries(r.backBy || {})) add(out.backBy, k, v);
		for (const [k, v] of Object.entries(r.legHist || {})) add(out.legHist, k, v);
		for (const [k, v] of Object.entries(r.backHist || {})) add(out.backHist, k, v);
		out.legs += r.legs || 0;
		out.backLegs += r.backLegs || 0;
		out.xp += r.xp || 0;
		out.passes += r.passes || 0;
		out.passBack += r.passBack || 0;
		out.passBackLegs += r.passBackLegs || 0;
		out.passedNever += r.passedNever || 0;
		for (const [k, v] of Object.entries(r.passesBy || {})) add(out.passesBy, k, v);
		for (const [k, v] of Object.entries(r.passBackBy || {})) add(out.passBackBy, k, v);
	}
	return out;
}

function table(title, arms) {
	const names = [...new Set(arms.flatMap(([, s]) => [...s.groups.keys()]))];
	names.sort((a, b) => Math.max(...arms.map(([, s]) => s.groups.get(b) || 0)) - Math.max(...arms.map(([, s]) => s.groups.get(a) || 0)));
	const lines = [`### ${title}`, '', `| Where the time goes | ${arms.map(([a, s]) => `${a} (${s.runs} runs, ${hours(s.seconds)} h)`).join(' | ')} |`, `|---|${arms.map(() => '---|').join('')}`];
	for (const n of names) lines.push(`| ${n} | ${arms.map(([, s]) => `${pct(s.groups.get(n) || 0, s.seconds)} (${hours(s.groups.get(n) || 0)} h)`).join(' | ')} |`);
	lines.push(`| Walking legs back to a place done and left (overlay) | ${arms.map(([, s]) => `${pct(s.back, s.seconds)} (${s.backLegs} of ${s.legs} legs)`).join(' | ')} |`);
	lines.push(`| Goals passed within 50 yards and left open (accept, work, hand-in) | ${arms.map(([, s]) => `${s.passes} (${['accept', 'work', 'turnin'].map((k) => s.passesBy.get(k) || 0).join(', ')})`).join(' | ')} |`);
	lines.push(`| Walking legs back to a goal passed earlier (overlay) | ${arms.map(([, s]) => `${pct(s.passBack, s.seconds)} (${s.passBackLegs} legs, ${s.passedNever} never back)`).join(' | ')} |`);
	lines.push(`| XP for each hour | ${arms.map(([, s]) => (s.xp / Math.max(1e-9, s.seconds / 3600)).toFixed(0)).join(' | ')} |`);
	lines.push('');
	lines.push(`| Walking, by what the leg goes to | ${arms.map(([a]) => a).join(' | ')} |`, `|---|${arms.map(() => '---|').join('')}`);
	const walks = [...new Set(arms.flatMap(([, s]) => [...s.buckets.keys()].filter((k) => k.startsWith('walk.'))))].sort();
	for (const k of walks) lines.push(`| ${k.slice(5)} | ${arms.map(([, s]) => `${pct(s.buckets.get(k) || 0, s.seconds)} (back ${pct(s.backBy.get(k.slice(5)) || 0, s.seconds)})`).join(' | ')} |`);
	lines.push('');
	const hist = (key) => {
		const m = new Map();
		for (const [, st] of arms) for (const [k, v] of st[key]) add(m, k, 0);
		return [...m.keys()].sort();
	};
	const keys = [...new Set([...hist('legHist'), ...hist('backHist')])];
	if (keys.length) {
		lines.push(`| Walking legs by how long the walk took | ${arms.map(([a]) => `${a} all legs | ${a} legs back`).join(' | ')} |`, `|---|${arms.map(() => '---|---|').join('')}`);
		for (const k of ['<1m', '1-3m', '3-6m', '6m+'].filter((x) => keys.includes(x))) {
			lines.push(`| ${k} | ${arms.map(([, st]) => `${pct(st.legHist.get(k) || 0, st.seconds)} | ${pct(st.backHist.get(k) || 0, st.seconds)}`).join(' | ')} |`);
		}
		lines.push('');
	}
	return lines.join('\n');
}

function main() {
	const args = process.argv.slice(2);
	const files = [];
	let by = null;
	let md = null;
	for (let i = 0; i < args.length; i++) {
		if (args[i] === '--by') by = args[++i];
		else if (args[i] === '--md') md = args[++i];
		else files.push(args[i]);
	}
	if (!files.length) {
		console.error('usage: node tools/sim-time.js runs.jsonl [...] [--by name] [--md out.md]');
		process.exit(2);
	}
	const rows = read(files).filter((r) => r.buckets);
	const armsOf = (rs) => [...new Set(rs.map((r) => r.arm || '?'))].sort().map((a) => [a, sums(rs.filter((r) => (r.arm || '?') === a))]);
	const parts = [table('All runs', armsOf(rows))];
	if (by) {
		for (const key of [...new Set(rows.map((r) => r[by]))].sort()) parts.push(table(`${by} ${key}`, armsOf(rows.filter((r) => r[by] === key))));
	}
	const text = parts.join('\n');
	if (md) fs.writeFileSync(md, text);
	console.log(text);
}

if (require.main === module) main();

module.exports = { groupOf, sums };
