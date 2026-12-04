'use strict';
// The guides the scenario simulator showed faster with the overlay (sim-verdicts.json), and the step moves the guide
// order sweep found and the simulator proved (moves-verdicts.json). The tool writes only these.

const fs = require('node:fs');
const path = require('node:path');
const { signature, guard } = require('./steps');

const FILE = path.join(__dirname, 'sim-verdicts.json');
const MOVES = path.join(__dirname, 'moves-verdicts.json');

// The sig of a run as the addon checks it: the written steps from..from+len-1.
function sigOf(guide, from, len) {
	const sigs = [];
	for (let i = 0; i < len; i++) sigs.push(signature(guide.steps[from - 1 + i]));
	return guard(sigs);
}

// `result` of analyse() without the guides the simulator did not show faster, plus the proven step moves. A guide
// whose entry says `replace` drops the runs the plain-run search found for it first. Changes `result`. `guides` are
// the compiled guides (the moves' guard is computed from their steps).
function shipped(result, guides) {
	const { keep } = JSON.parse(fs.readFileSync(FILE, 'utf8'));
	for (const id of Object.keys(result)) if (!keep[id]) delete result[id];
	const { guides: moves } = JSON.parse(fs.readFileSync(MOVES, 'utf8'));
	for (const [id, m] of Object.entries(moves)) {
		const guide = guides && guides.get(id);
		if (!guide) continue;
		if (m.replace) delete result[id];
		const entry = result[id] || (result[id] = { n: guide.steps.length, title: guide.title, runs: [] });
		for (const r of m.runs) entry.runs.push({ from: r.from, sig: sigOf(guide, r.from, r.order.length), order: r.order, races: r.races, seconds: r.seconds });
		entry.runs.sort((a, b) => a.from - b.from);
		if (!entry.runs.length) delete result[id];
	}
	return result;
}

module.exports = { shipped, FILE, MOVES, sigOf };
