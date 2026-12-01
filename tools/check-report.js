#!/usr/bin/env node
// Checks a pasted routing report against the rules of the scenario tests that a report can show (tools/lib/report-rules.js).
//
//   node tools/check-report.js report.txt      "-" reads standard input
//
// Prints one line for each rule that broke and exits 1; prints nothing and exits 0 when none did.
'use strict';
const fs = require('node:fs');
const { lintReport } = require('./lib/report-rules');

function main(argv) {
	if (argv.length !== 1) {
		console.error(fs.readFileSync(__filename, 'utf8').split('\n').slice(1, 6).map((l) => l.replace(/^\/\/ ?/, '')).join('\n'));
		return 2;
	}
	const text = fs.readFileSync(argv[0] === '-' ? 0 : argv[0], 'utf8');
	const faults = lintReport(text);
	for (const f of faults) console.log(`${f.rule} at ${f.at}: ${f.msg}`);
	return faults.length ? 1 : 0;
}

if (require.main === module) process.exitCode = main(process.argv.slice(2));

module.exports = { main };
