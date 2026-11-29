#!/usr/bin/env node
// Plays a pasted routing report in the simulator: the character as the report found it (race, class, level, finished
// quests, quest log, place), on the current build, in each mode. It shows where the modes part ways. docs/BENCH.md.
//
//   node tools/replay-report.js report.txt [--arms D,F,L,O] [--open own|login] [--bin PATH] [--out rows.jsonl]
//                               [--start start.json]
//
// "-" reads the report from standard input. --open own keeps the guide the report names (the default); --open login
// plays the login's own choice of guide. --start keeps the start file the report made, --out keeps the rows.
// A report from a build without the "Finished quests" line has no start: the tool says so.
'use strict';
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const bench = require('./lib/bench');
const { parseReport } = require('./lib/routing-report');
const { replayStart } = require('./lib/replay');
const cli = require('./bench');

const percent = (r) => `${r >= 1 ? '+' : ''}${((r - 1) * 100).toFixed(1)}%`;

// The table of one replay: a row for each mode, with its time to the target level against the guide's order (D).
function table(rows) {
	const d = rows.find((r) => r.arm === 'D');
	const lines = ['| Mode | Level | Seconds | Against D | Yards | Back-walk | Arrow reversals |', '|---|---|---|---|---|---|---|'];
	for (const r of rows) {
		const against = d && d !== r ? percent(bench.ratio(d, r)) : '-';
		lines.push(`| ${r.arm} | ${r.level}${r.reached ? '' : ' (not reached)'} | ${Math.round(r.seconds)} | ${against} | ${Math.round(r.yards)} | ${Math.round(r.back)} s | ${r.reversals} |`);
	}
	return lines.join('\n');
}

function main(argv) {
	const o = cli.args(argv);
	if (o._.length !== 1) {
		console.error(fs.readFileSync(__filename, 'utf8').split('\n').slice(1, 11).map((l) => l.replace(/^\/\/ ?/, '')).join('\n'));
		return 2;
	}
	const text = fs.readFileSync(o._[0] === '-' ? 0 : o._[0], 'utf8');
	const report = parseReport(text);
	const { start, problems, notes } = replayStart(report, { open: o.open });
	if (!start) {
		console.error(`The report cannot be replayed:\n${problems.map((p) => `  - ${p}`).join('\n')}`);
		return 1;
	}
	const file = o.start ? path.resolve(o.start) : path.join(os.tmpdir(), `replay-${process.pid}.json`);
	fs.writeFileSync(file, JSON.stringify(start));
	const rowsFile = cli.play({ set: [], bin: cli.binary(o), replay: file, arms: o.arms || 'D,F,L,O', trace: true, out: o.out });
	const rows = bench.parse(fs.readFileSync(rowsFile, 'utf8'));
	if (!o.start) fs.rmSync(file, { force: true });
	if (!o.out) fs.rmSync(rowsFile, { force: true });

	console.log(`## Replay of a routing report\n`);
	console.log(`${start.race} ${start.class.toLowerCase()}, level ${start.level}, guide ${start.snap.guide}, ${start.snap.done.length} finished quests, ${start.snap.log.length} in the log. Time to level ${start.level + 3}.\n`);
	console.log(table(rows));
	const d = rows.find((r) => r.arm === 'D');
	if (d) for (const r of rows.filter((x) => x !== d && x.arm !== 'O')) console.log(`\n${bench.divergeText(d, r)}`);
	else console.log('\nNo first divergence: it compares with the mode D, which was not played.');
	if (notes.length) console.log(`\nWhat the report could not say:\n${notes.map((n) => `- ${n}`).join('\n')}`);
	return 0;
}

if (require.main === module) {
	try {
		process.exitCode = main(process.argv.slice(2));
	} catch (e) {
		console.error(e.message);
		process.exitCode = 2;
	}
}

module.exports = { table };
