#!/usr/bin/env node
// Plays every saved routing report as a simulator start (tools/replay-report.js, one report), and fails when a
// play breaks a rule of the bench: a stuck player, a scenario rule, more than one arrow reversal. The time of each mode
// against the guide's order goes in the table; it never fails the run, because one start moves a few percent by chance
// and a report in a short side guide (the Cozy Sleeping Bag chain) runs out of its time without the level.
//
//   node tools/replay-fixtures.js [--bin PATH --cwd DIR] [--arms D,F] [--dir DIR] [--md table.md]
//
// The folders are tests/fixtures/routing-reports and tests/fixtures/replay unless --dir names others. A report from a
// build before the "Finished quests" line has no start: the table lists it as skipped. docs/BENCH.md.
'use strict';
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const bench = require('./lib/bench');
const { parseReport } = require('./lib/routing-report');
const { replayStart } = require('./lib/replay');
const cli = require('./bench');

const ROOT = path.join(__dirname, '..');
const DIRS = ['tests/fixtures/routing-reports', 'tests/fixtures/replay'];

// The report files of the folders, sorted by name.
function reportFiles(dirs) {
	const out = [];
	for (const d of dirs) {
		const dir = path.resolve(ROOT, d);
		if (!fs.existsSync(dir)) continue;
		for (const f of fs.readdirSync(dir).sort()) if (f.endsWith('.txt')) out.push(path.join(dir, f));
	}
	return out;
}

// One row of the table for a report's play: its name, then one cell for each mode, and the words of what it broke.
function summarize(name, start, rows) {
	const d = rows.find((r) => r.arm === 'D');
	const cells = rows.map((r) => {
		const against = d && d !== r ? ` (${((bench.ratio(d, r) - 1) * 100).toFixed(1)}%)` : '';
		return `${r.arm} ${Math.round(r.seconds)} s${r.reached ? '' : ' (level not reached)'}${against}, ${r.reversals} reversal${r.reversals === 1 ? '' : 's'}`;
	});
	const broke = [];
	for (const r of rows) {
		const b = bench.broken(r);
		if (b.stuck) broke.push(`${r.arm} stuck at ${r.stuckAt ?? '?'}`);
		if (b.breaks) broke.push(`${r.arm} ${r.breaks} rule break${r.breaks === 1 ? '' : 's'}`);
		if (b.reversals) broke.push(`${r.arm} ${r.reversals} arrow reversals`);
	}
	return { name, line: `| ${name} | ${start.race} ${start.class.toLowerCase()} ${start.level} | ${cells.join(' · ')} | ${broke.length ? broke.join('; ') : 'none'} |`, broke };
}

function main(argv) {
	const o = cli.args(argv);
	const dirs = o.dir ? [o.dir] : DIRS;
	const bin = cli.binary(o);
	const lines = ['| Report | Character | Modes (time to level + 3) | Broke |', '|---|---|---|---|'];
	const skipped = [];
	let failed = 0;
	for (const file of reportFiles(dirs)) {
		const name = path.basename(file, '.txt');
		const { start, problems } = replayStart(parseReport(fs.readFileSync(file, 'utf8')), { open: o.open });
		if (!start) {
			skipped.push(`${name}: ${problems[0] || 'no start'}`);
			continue;
		}
		const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'replay-fixtures-'));
		try {
			const startFile = path.join(tmp, 'start.json');
			fs.writeFileSync(startFile, JSON.stringify(start));
			const rowsFile = cli.play({ set: [], bin, cwd: o.cwd, replay: startFile, arms: o.arms || 'D,F', trace: false, out: path.join(tmp, 'rows.jsonl') });
			const row = summarize(name, start, bench.parse(fs.readFileSync(rowsFile, 'utf8')));
			lines.push(row.line);
			if (row.broke.length) failed++;
		} finally {
			fs.rmSync(tmp, { recursive: true, force: true });
		}
	}
	const text = `## Saved routing reports, replayed\n\n${lines.join('\n')}\n${skipped.length ? `\nNot replayed (no start in the report):\n${skipped.map((s) => `- ${s}`).join('\n')}\n` : ''}`;
	console.log(text);
	if (o.md) fs.writeFileSync(o.md, text);
	return failed ? 1 : 0;
}

if (require.main === module) {
	try {
		process.exitCode = main(process.argv.slice(2));
	} catch (e) {
		console.error(e.message);
		process.exitCode = 2;
	}
}

module.exports = { reportFiles, summarize };
