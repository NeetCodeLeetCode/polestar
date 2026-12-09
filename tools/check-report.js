#!/usr/bin/env node
// Checks a pasted routing report against the rules of the scenario tests that a report can show (tools/lib/report-rules.js).
//
//   node tools/check-report.js report.txt      "-" reads standard input
//   node tools/check-report.js HopHopQuest_SessionLog.lua   each session of the session log, as one report
//
// Prints one line for each rule that broke and exits 1; prints nothing and exits 0 when none did.
'use strict';
const fs = require('node:fs');
const { lintReport } = require('./lib/report-rules');
const { reportsIn } = require('./lib/session-log');

function main(argv) {
	if (argv.length !== 1) {
		console.error(fs.readFileSync(__filename, 'utf8').split('\n').slice(1, 7).map((l) => l.replace(/^\/\/ ?/, '')).join('\n'));
		return 2;
	}
	let broke = 0;
	for (const one of reportsIn(fs.readFileSync(argv[0] === '-' ? 0 : argv[0], 'utf8'))) {
		if (one.text == null) continue;
		const faults = lintReport(one.text);
		for (const f of faults) console.log(`${one.head ? `${one.head.split(' · ')[0]}: ` : ''}${f.rule} at ${f.at}: ${f.msg}`);
		broke += faults.length;
	}
	return broke ? 1 : 0;
}

if (require.main === module) process.exitCode = main(process.argv.slice(2));

module.exports = { main };
