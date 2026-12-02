'use strict';
// The scenario rules a pasted routing report can show (tools/lib/report-rules.js, tools/check-report.js), on the
// reports of tests/fixtures/routing-reports/. Plain Node: no Lua, no game data.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { lintReport } = require('../tools/lib/report-rules');
const { main } = require('../tools/check-report');

const DIR = path.join(__dirname, 'fixtures', 'routing-reports');
const read = (name) => fs.readFileSync(path.join(DIR, name), 'utf8');

test('a report with no fault breaks no rule', () => {
	assert.deepEqual(lintReport(read('clean-start-stuck-step.txt')), []);
});

test('a pick-up guide that goes step by step, with a click in the middle, breaks no rule', () => {
	// Blackfathom Deeps' pick-up guide: the Damp Note at the entrance, its delivery at Zoram'gar, then the run.
	assert.deepEqual(lintReport(read('blackfathom-pickup-and-turnins.txt')), []);
});

test('a flip the player made with a click is not a fault', () => {
	assert.deepEqual(lintReport(read('next-stop-trip-flip.txt')), []);
});

test('an objective let go as a walk away 11 s after it was taken breaks no-quick-walk-away', () => {
	const faults = lintReport(read('quick-walk-away.txt'));
	assert.equal(faults.length, 1, JSON.stringify(faults));
	assert.equal(faults[0].rule, 'no-quick-walk-away');
	assert.equal(faults[0].at, '03:36:41');
	assert.match(faults[0].msg, /11 s after it took it/);
});

test('a step the reorder handed back as a walk away and kept out for minutes while it saved over the bar breaks no-long-reorder-rest', () => {
	const faults = lintReport(read('reorder-rested-at-camp.txt'));
	assert.equal(faults.length, 1, JSON.stringify(faults));
	assert.equal(faults[0].rule, 'no-long-reorder-rest');
	assert.equal(faults[0].at, '17:50:38');
	assert.match(faults[0].msg, /kept it out for 352 s while it still saved 21.4 s/);
});

test('a reorder rest that ends once the saving falls under the bar is no fault', () => {
	const text = read('reorder-rested-at-camp.txt').replace(/saved (21\.4|53\.5|73|80\.3)/g, 'saved 12');
	assert.deepEqual(lintReport(text), []);
});

test('a collect line let go as a walk away 16 s after it was taken, by a build before the nearest-edge fix, breaks no-quick-walk-away', () => {
	// Build 395164b7 measured a held objective to its spot centre: at the line (walk 0 s) it still handed the line back.
	const faults = lintReport(read('collect-line-walk-away-old-build.txt'));
	assert.equal(faults.length, 1, JSON.stringify(faults));
	assert.equal(faults[0].rule, 'no-quick-walk-away');
	assert.equal(faults[0].at, '14:28:05');
	assert.match(faults[0].msg, /16 s after it took it/);
});

test('an arrow that goes back to its first place by itself within 30 s breaks no-flip-flop', () => {
	// The guide's goal, the vermin, the guide's goal again 21 s later, the last change for no walk away.
	const text = read('quick-walk-away.txt')
		.replace('03:36:00 (80 s ago)', '03:36:20 (60 s ago)')
		.replace(' · because went back to the guide: you walked away from the line, it rests', ' · because the line was done');
	const faults = lintReport(text);
	assert.deepEqual(faults.map((f) => f.rule), ['no-flip-flop'], JSON.stringify(faults));
	assert.match(faults[0].msg, /after 21 s, with no click/);
});

test('a flip slower than 30 s is no fault', () => {
	const text = read('quick-walk-away.txt')
		.replace(' · because went back to the guide: you walked away from the line, it rests', ' · because the line was done');
	assert.deepEqual(lintReport(text), []);
});

test('the command prints nothing and exits 0 for a clean report, and 1 for a fault', () => {
	const lines = [];
	const log = console.log;
	console.log = (l) => lines.push(l);
	try {
		assert.equal(main([path.join(DIR, 'clean-start-stuck-step.txt')]), 0);
		assert.equal(main([path.join(DIR, 'quick-walk-away.txt')]), 1);
	} finally {
		console.log = log;
	}
	assert.equal(lines.length, 1);
	assert.match(lines[0], /^no-quick-walk-away at 03:36:41:/);
});

test('a trip by itself 20 s after the player pressed Back, and a trip that let go and came back, break back-holds and no-trip-restart', () => {
	// The user's report of 2026-12-02 (build fd1db753b): Next stop to Mebok Mizzyrix let go of the arrow for its own
	// quest's accept and came back 7 s later; then a Back at 20:28:22 and a trip to the Festival Talespinner at 20:28:42.
	const faults = lintReport(read('festival-trip-after-back.txt'));
	const byRule = Object.fromEntries(faults.map((f) => [f.rule, f]));
	assert.equal(faults.length, 2, JSON.stringify(faults));
	assert.equal(byRule['no-trip-restart'].at, '20:27:59');
	assert.match(byRule['no-trip-restart'].msg, /7 s later \(via objective\)/);
	assert.equal(byRule['back-holds'].at, '20:28:42');
	assert.match(byRule['back-holds'].msg, /20 s after the player pressed Back/);
});
