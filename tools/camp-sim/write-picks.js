#!/usr/bin/env node
// Writes data/camp-order/<guide>.json from the optimizer's rows (tools/camp-sim/optimize.js): the steps it ships,
// each changed goal with its primary camps ("all" for every spot open) and the step's test seconds, today and with
// the picks. A goal two shipped steps both pick (the same quest objective) keeps the pick that saves more.
//
// With --confirm (one or more), a later check on other fresh seeds (tools/camp-sim/check.js) drops every step that is slower in
// total there, or that has a world over 5 percent slower.
//
//   node tools/camp-sim/write-picks.js [--confirm camp-sim-results.json] camp-picks-0.json [camp-picks-1.json ...]
'use strict';
const fs = require('node:fs');
const path = require('node:path');

const DATA = path.join(__dirname, '..', '..', 'data', 'camp-order');
const PROOF = 'Camp sim (tools/camp-sim/optimize.js) with respawns, calibrated on a report (102 s a Tumbled Crystal). Per goal: today\'s camps, every spot open, the alternatives alone, the dense camps and the two densest. A step\'s mix is picked on seeds 1-4, confirmed on seeds 51-54, and tested on fresh seeds 201-216 at respawn 180, 300 and 420 s in calm, jungle and busy worlds and with others crowding today\'s densest camp and the pick\'s. Ships only with at least 2 percent less step time and no world over 2 percent slower, then again on seeds 301-308 and 401-408: no step slower in total, no world over 5 percent slower. The camp release and the worn-camp hop limit run in both arms. stepSeconds: the whole step, today and with the picks.';

const WORST = 5;

// Steps the second check refuses: "guide#step".
function refused(check) {
	const out = new Set();
	for (const s of check.steps) {
		const w = Object.values(s.worlds);
		const a = w.reduce((x, v) => x + v.today, 0), b = w.reduce((x, v) => x + v.picks, 0);
		if (b > a || w.some((v) => v.change > WORST)) out.add(`${s.guide}#${s.step}`);
	}
	return out;
}

function write(rows, drop = new Set()) {
	const byGuide = new Map();
	for (const r of rows.filter((x) => x.verdict === 'ship' && !drop.has(`${x.guide}#${x.step}`))) {
		const saved = r.test.today - r.test.picks;
		for (const p of r.picks) {
			if (p.option === 'today' || p.quest == null) continue;
			const k = `${p.t}:${p.quest}:${p.oi}`;
			const goals = byGuide.get(r.guide) || new Map();
			byGuide.set(r.guide, goals);
			const had = goals.get(k);
			if (had && had.saved >= saved) continue;
			goals.set(k, { saved, goal: { step: r.step, t: p.t, quest: p.quest, oi: p.oi, name: p.name, primary: p.all ? 'all' : p.primary, stepSeconds: [r.test.today, r.test.picks] } });
		}
	}
	for (const f of fs.readdirSync(DATA).filter((x) => x.endsWith('.json'))) fs.unlinkSync(path.join(DATA, f));
	let files = 0, goals = 0;
	for (const [guide, map] of [...byGuide].sort()) {
		const list = [...map.values()].map((v) => v.goal).sort((a, b) => a.step - b.step || a.quest - b.quest || a.oi - b.oi);
		const lines = ['{', `  "guide": ${JSON.stringify(guide)},`, `  "proof": ${JSON.stringify(PROOF)},`, '  "goals": ['];
		list.forEach((g, i) => lines.push(`    ${JSON.stringify(g)}${i < list.length - 1 ? ',' : ''}`));
		lines.push('  ]', '}', '');
		fs.writeFileSync(path.join(DATA, guide.replace(/\//g, '-') + '.json'), lines.join('\n'));
		files++; goals += list.length;
	}
	console.log('wrote', files, 'guides,', goals, 'goals');
}

if (require.main === module) {
	const args = process.argv.slice(2);
	const drop = new Set();
	for (let at = args.indexOf('--confirm'); at >= 0; at = args.indexOf('--confirm')) {
		for (const k of refused(JSON.parse(fs.readFileSync(args.splice(at, 2)[1], 'utf8')))) drop.add(k);
	}
	if (drop.size) console.log('dropped by the second check:', [...drop].sort().join(', '));
	write(args.flatMap((f) => JSON.parse(fs.readFileSync(f, 'utf8'))), drop);
}
module.exports = { write, refused };
