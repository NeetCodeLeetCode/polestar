#!/usr/bin/env node
'use strict';
// The guide order sweep: every step of every leveling guide that can move across the steps it does not depend on, ranked
// by the walk it saves (an estimate; the scenario simulator prices the candidates, see engine-guide-order-sweep.rs).
//
//   node tools/guide-order-sweep.js [--guide TEXT] [--json FILE] [--lua FILE --slot N]
//
// --json writes every candidate. --lua writes the overlay data file (Core/GuideOrderData.lua's shape) holding the
// N-th candidate of each guide (slot 0 is the best), for the simulator to play one candidate a guide at a time.

const fs = require('node:fs');
const { parseArgs } = require('./lib/cli');
const { loadCompiled } = require('./lib/guide-audit/compiled');
const { loadRef } = require('./lib/guide-audit/refdata');
const { variantsOf } = require('./lib/guide-order/steps');
const { candidates } = require('./lib/guide-order/moves');
const { lua } = require('./lib/guide-order/render');

const USAGE = 'usage: node tools/guide-order-sweep.js [--guide TEXT] [--json FILE] [--lua FILE --slot N]';

function sweep({ guides, ref, only }) {
	const out = {};
	for (const g of guides.values()) {
		if (g.category !== 'Leveling' || (only && !only(g))) continue;
		const variants = variantsOf(guides, g.id);
		if (!variants.length) continue;
		const list = candidates(ref, g, variants).sort((a, b) => b.seconds - a.seconds);
		if (list.length) out[g.id] = { n: g.steps.length, title: g.title, minLevel: g.minLevel, maxLevel: g.maxLevel, runs: list };
	}
	return out;
}

function main(argv) {
	const { opts, error } = parseArgs(argv, { flags: [], options: ['--guide', '--json', '--lua', '--slot'] });
	if (error) throw new Error(error);
	if (opts.help) return console.log(USAGE);
	const result = sweep({ guides: loadCompiled(), ref: loadRef(), only: opts.guide ? (g) => g.id.includes(opts.guide) : null });
	if (opts.json) fs.writeFileSync(opts.json, `${JSON.stringify(result, null, '\t')}\n`);
	if (opts.lua) {
		const slot = Number(opts.slot || 0);
		const pick = {};
		for (const [id, g] of Object.entries(result)) if (g.runs[slot]) pick[id] = { ...g, runs: [g.runs[slot]] };
		fs.writeFileSync(opts.lua, lua(pick));
	}
	if (!opts.json && !opts.lua) {
		for (const [id, g] of Object.entries(result)) for (const r of g.runs) console.log(`${r.seconds}\t${id}\tfrom ${r.from}\t${r.order.join(',')}\t${r.races.join(',')}`);
	}
}

if (require.main === module) {
	try { main(process.argv.slice(2)); } catch (e) { console.error(e.message); console.error(USAGE); process.exit(2); }
}
module.exports = { sweep, main };
