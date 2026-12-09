#!/usr/bin/env node
// Checks the level sim's camp price (addon/HopHopQuest/Core/Course/CampModel.lua, CampModel.seconds) against the camp sim, which plays
// each mob. For every kill goal with 2+ camps, the player starts in the camp the arrow picks first; the camp sim
// gives the seconds for the goal's kills (calm world, respawn 180, 300 and 420 s, seeds 1-4), and the Lua model
// gives its price from that camp's spawns. Prints the seconds a kill of both by camp size, and the `spacing` that fits
// the camp sim best below a typical camp: a ratio near 1 in every row means the model prices small and large camps as
// the camp sim does. Needs lua5.1 (or $LUA) on the path.
//
//   node tools/camp-sim/model-check.js [--out model-check.json]
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const { execFileSync } = require('node:child_process');
const { run } = require('./sim');
const { buildCases } = require('./cases');
const { RULES } = require('./optimize');
const { MODEL, RESPAWNS } = require('./model');

const FIGHT = 20, SPEED = 9.1, PATH = 1.3; // the camp sim's fight seconds, yards a second and path factor (sim.js P)
const PER_YARD = PATH / SPEED;
const SEEDS = [1, 2, 3, 4];
const arg = (name, dflt) => { const i = process.argv.indexOf(name); return i > 0 ? process.argv[i + 1] : dflt; };

function main() {
	const rows = [];
	for (const c of buildCases()) {
		if (c.kind !== 'goal' || c.goal.t !== 'kill') continue;
		const yd = (a, b) => Math.hypot(((a.x - b.x) / 100) * c.W, ((a.y - b.y) / 100) * c.H);
		const at = { x: c.start[0], y: c.start[1] };
		const first = c.goal.spots.filter((s) => !s.alt).sort((a, b) => Math.max(0, yd(a, at) - a.r) - Math.max(0, yd(b, at) - b.r))[0];
		const n = c.goal.spots.filter((s) => yd(s, first) - s.r <= MODEL.cluster).reduce((a, s) => a + s.n, 0);
		const cfg = { ...c, start: [first.x, first.y], exit: [first.x, first.y] };
		let t = 0, k = 0;
		for (const r of RESPAWNS) for (const s of SEEDS) { t += run({ ...cfg, respawn: r }, 'dry', s * 1000 + 7, RULES).t; k++; }
		rows.push({ name: c.name, kills: c.goal.need, n, sim: t / k });
	}
	// The Lua model's price of each row: one kill in a typical camp is the camp sim's median there.
	const med = (xs) => { const s = [...xs].sort((a, b) => a - b); return s.length ? s[Math.floor(s.length / 2)] : null; };
	const each = med(rows.filter((r) => r.n >= MODEL.typical).map((r) => r.sim / r.kills));
	const lua = process.env.LUA || 'lua5.1';
	const file = path.join(__dirname, '..', '..', 'addon', 'HopHopQuest', 'Core', 'Course', 'CampModel.lua');
	const body = rows.map((r) => `print(CAMP_MODEL.seconds(${r.kills}, ${r.n}, 0, ${each}, ${PER_YARD}))`).join('\n');
	const out = execFileSync(lua, ['-e', `CAMP_MODEL = dofile(${JSON.stringify(file)})\n${body}`], { encoding: 'utf8' }).trim().split('\n').map(Number);
	rows.forEach((r, i) => { r.model = out[i]; r.ratio = r.sim / r.model; });
	const buckets = [[1, 1], [2, 2], [3, 4], [5, 6], [7, 9], [10, 13], [14, 20], [21, 40], [41, 1e9]];
	const table = buckets.map(([lo, hi]) => {
		const b = rows.filter((r) => r.n >= lo && r.n <= hi);
		return { spawns: hi > 1e8 ? `${lo}+` : `${lo}-${hi}`, goals: b.length, simPerKill: +(med(b.map((r) => r.sim / r.kills)) || 0).toFixed(1), modelPerKill: +(med(b.map((r) => r.model / r.kills)) || 0).toFixed(1), ratio: +(med(b.map((r) => r.ratio)) || 0).toFixed(2) };
	});
	console.table(table);
	// The spacing that fits best: the least squared log ratio of the medians below a typical camp, by camp size.
	const small = buckets.filter(([lo]) => lo < MODEL.typical).map(([lo, hi]) => rows.filter((r) => r.n >= lo && r.n <= hi));
	let fit = null;
	for (let sp = 100; sp <= 1000; sp += 10) {
		const extra = (n) => Math.max(0, sp * (1 / Math.sqrt(n) - 1 / Math.sqrt(MODEL.typical)));
		const err = small.reduce((a, b) => a + b.length * Math.log(med(b.map((r) => r.sim / r.kills)) / (each + extra(med(b.map((r) => r.n))) * PER_YARD)) ** 2, 0);
		if (!fit || err < fit.err) fit = { spacing: sp, err };
	}
	console.log(`one kill in a typical camp (${MODEL.typical}+ spawns): ${each.toFixed(1)} s; best spacing ${fit.spacing} yd, the model has ${MODEL.spacing}`);
	// Spearman-free check: share of goal pairs (sorted by camp size) that both sims order the same way.
	let same = 0, pairs = 0;
	for (let i = 0; i < rows.length; i++) for (let j = i + 1; j < rows.length; j += 7) {
		const a = rows[i], b = rows[j];
		if (a.kills !== b.kills) continue;
		const ds = Math.sign(a.sim - b.sim), dm = Math.sign(a.model - b.model);
		if (ds === 0 || dm === 0) continue;
		pairs++; if (ds === dm) same++;
	}
	console.log(`pairs with the same kills ordered the same way: ${same} of ${pairs}`);
	const outFile = arg('--out', null);
	if (outFile) fs.writeFileSync(outFile, JSON.stringify({ model: MODEL, each, fit: fit.spacing, table, same, pairs, rows }, null, 1));
}
main();
