#!/usr/bin/env node
// Scores pasted routing reports and keeps a running log, so builds can be compared. Offline: it reads text files.
//
//   node tools/score-report.js report.txt [more.txt ...] [--build <hash>] [--label <text>] [--log scorecards.jsonl]
//                              [--md scorecards.md] [--json]
//   node tools/score-report.js --history scorecards.jsonl     # the log as a Markdown page
//   node tools/score-report.js HopHopQuest_SessionLog.lua [--session <n>]   # the session log's saved file
//
// Give "-" as the file to read the report from standard input. The session log's saved file
// (WTF/Account/<account>/SavedVariables/HopHopQuest_SessionLog.lua) scores each session as one report that holds every
// change of the session (tools/lib/session-log.js); --session scores only the n-th, counted from 1, oldest first. --log adds one JSON line for each report (a
// report already in the log under the same build is skipped). --md writes the Markdown page from the log.
// docs/SCORECARD.md explains each number.
'use strict';
const fs = require('fs');
const { scoreReport, formatCard, readLog, appendEntry, makeEntry, formatHistory } = require('./lib/report-score');
const { reportsIn } = require('./lib/session-log');

const FLAGS = new Set(['--build', '--label', '--log', '--md', '--history', '--now', '--session']);

function parseArgs(argv) {
	const opts = { files: [], json: false };
	for (let i = 0; i < argv.length; i++) {
		const a = argv[i];
		if (FLAGS.has(a)) {
			if (i + 1 >= argv.length) throw new Error(`${a} needs a value`);
			opts[a.slice(2)] = argv[++i];
		} else if (a === '--json') {
			opts.json = true;
		} else if (a === '--help' || a === '-h') {
			opts.help = true;
		} else if (a.startsWith('--')) {
			throw new Error(`unknown option ${a}`);
		} else {
			opts.files.push(a);
		}
	}
	if (opts.build && !/^[A-Za-z0-9._+-]{1,64}$/.test(opts.build)) throw new Error('--build takes a commit hash or a short tag, with no spaces');
	if (opts.session != null && !/^[1-9]\d*$/.test(opts.session)) throw new Error('--session takes a number from 1');
	return opts;
}

const USAGE = 'usage: node tools/score-report.js <report.txt|HopHopQuest_SessionLog.lua|-> [...] [--build <hash>] [--label <text>] [--log <file.jsonl>] [--md <file.md>] [--json] [--session <n>]\n       node tools/score-report.js --history <file.jsonl>';

function main(argv, io = { out: (s) => process.stdout.write(`${s}\n`), read: (f) => fs.readFileSync(f === '-' ? 0 : f, 'utf8') }) {
	const opts = parseArgs(argv);
	if (opts.help || (!opts.files.length && !opts.history)) {
		io.out(USAGE);
		return opts.help ? 0 : 1;
	}
	if (opts.history) {
		io.out(formatHistory(readLog(opts.history)));
		return 0;
	}
	for (const file of opts.files) {
		for (const one of reportsIn(io.read(file), opts)) {
			if (one.head && !opts.json) io.out(one.head);
			if (one.text == null) {
				io.out('');
				continue;
			}
			const scored = scoreReport(one.text, { build: one.build });
			if (opts.json) io.out(JSON.stringify({ id: scored.id, card: scored.card }));
			else io.out(formatCard(scored.card, scored.id).join('\n'));
			if (opts.log) {
				const added = appendEntry(opts.log, makeEntry(scored, { label: one.label, now: opts.now }));
				io.out(added ? `Added to ${opts.log}` : `Already in ${opts.log} (same report, same build)`);
			}
			io.out('');
		}
	}
	if (opts.md) {
		if (!opts.log) throw new Error('--md needs --log');
		fs.writeFileSync(opts.md, formatHistory(readLog(opts.log)));
	}
	return 0;
}

if (require.main === module) {
	try {
		process.exitCode = main(process.argv.slice(2));
	} catch (e) {
		process.stderr.write(`score-report: ${e.message}\n`);
		process.exitCode = 1;
	}
}

module.exports = { main, parseArgs };
