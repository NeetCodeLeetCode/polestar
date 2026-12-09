#!/usr/bin/env node
// Unpacks the session log's saved file (WTF/Account/<account>/SavedVariables/HopHopQuest_SessionLog.lua, written by
// addon/HopHopQuest_SessionLog) into text files to read: for each session its timeline, each routing report it kept, and
// one report built from the whole session that tools/score-report.js scores. Offline: it reads the file, never runs it.
//
//   node tools/session-log.js HopHopQuest_SessionLog.lua                 # one summary line for each session
//   node tools/session-log.js HopHopQuest_SessionLog.lua --out <folder>  # and the files, in <folder>/session-<n>/
//   node tools/session-log.js HopHopQuest_SessionLog.lua --session 2 --out <folder>
//
// In each session folder: timeline.txt, whole-session-report.txt, and report-<nn>-<HHMMSS>.txt for each snapshot.
'use strict';
const fs = require('fs');
const path = require('path');
const { readSessions, sessionReport, timelineText } = require('./lib/session-log');

const USAGE = 'usage: node tools/session-log.js <HopHopQuest_SessionLog.lua> [--out <folder>] [--session <n>]';

function parseArgs(argv) {
	const opts = { files: [] };
	for (let i = 0; i < argv.length; i++) {
		const a = argv[i];
		if (a === '--out' || a === '--session') {
			if (i + 1 >= argv.length) throw new Error(`${a} needs a value`);
			opts[a.slice(2)] = argv[++i];
		} else if (a === '--help' || a === '-h') opts.help = true;
		else if (a.startsWith('--')) throw new Error(`unknown option ${a}`);
		else opts.files.push(a);
	}
	if (opts.session != null && !/^[1-9]\d*$/.test(opts.session)) throw new Error('--session takes a number from 1');
	return opts;
}

function main(argv, io = { out: (s) => process.stdout.write(`${s}\n`), read: (f) => fs.readFileSync(f) }) {
	const opts = parseArgs(argv);
	if (opts.help || opts.files.length !== 1) {
		io.out(USAGE);
		return opts.help ? 0 : 1;
	}
	const sessions = readSessions(io.read(opts.files[0]));
	if (!sessions.length) {
		io.out('The file holds no session.');
		return 1;
	}
	sessions.forEach((s, i) => {
		const n = i + 1;
		if (opts.session != null && Number(opts.session) !== n) return;
		const head = timelineText(s).split('\n').slice(0, 2).join(' · ');
		io.out(`Session ${n}: ${head}`);
		if (!opts.out) return;
		const dir = path.join(opts.out, `session-${n}`);
		fs.mkdirSync(dir, { recursive: true });
		fs.writeFileSync(path.join(dir, 'timeline.txt'), `${timelineText(s)}\n`);
		if (s.snapshots.length) fs.writeFileSync(path.join(dir, 'whole-session-report.txt'), `${sessionReport(s)}\n`);
		s.snapshots.forEach((snap, k) => {
			const name = `report-${String(k + 1).padStart(2, '0')}-${(snap.time || '000000').replace(/:/g, '')}.txt`;
			fs.writeFileSync(path.join(dir, name), `Why: ${snap.why || 'unknown'} · built in ${snap.ms == null ? '?' : snap.ms} ms\n${snap.text}\n`);
		});
		io.out(`  wrote ${dir}`);
	});
	return 0;
}

if (require.main === module) {
	try {
		process.exitCode = main(process.argv.slice(2));
	} catch (e) {
		process.stderr.write(`session-log: ${e.message}\n`);
		process.exitCode = 1;
	}
}

module.exports = { main, parseArgs };
