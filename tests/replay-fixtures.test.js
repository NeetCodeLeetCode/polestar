'use strict';
// tools/replay-fixtures.js: which reports it plays, and what counts as a broken play. The play itself needs the Rust
// test binary and is not run here. Plain Node.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { reportFiles, summarize } = require('../tools/replay-fixtures');
const { parseReport } = require('../tools/lib/routing-report');
const { replayStart } = require('../tools/lib/replay');

const start = { race: 'Tauren', class: 'DRUID', level: 29 };
const row = (arm, o = {}) => ({ arm, seconds: 1000, reached: true, reversals: 0, stuck: false, breaks: 0, target: 32, level: 32, xp: 100, ...o });

test('it lists the saved reports of both folders, sorted, and nothing else', () => {
	const names = reportFiles(['tests/fixtures/routing-reports', 'tests/fixtures/replay']).map((f) => path.basename(f));
	assert.ok(names.includes('festival-trip-after-back.txt') && names.includes('gnome-warlock-34.txt'), names.join(', '));
	assert.ok(names.every((n) => n.endsWith('.txt')));
	assert.deepEqual(reportFiles(['tests/fixtures/no-such-folder']), []);
});

test('a play with no stuck player, no rule break and one reversal at most breaks nothing', () => {
	const out = summarize('a', start, [row('D'), row('F', { seconds: 1040, reversals: 1 })]);
	assert.deepEqual(out.broke, []);
	assert.match(out.line, /D 1000 s, 0 reversals · F 1040 s \(4\.0%\), 1 reversal \| none \|$/);
});

test('a stuck player, a rule break and a second reversal each break the play', () => {
	const out = summarize('a', start, [row('D', { stuck: true, stuckAt: 'step 4' }), row('F', { breaks: 2, reversals: 2 })]);
	assert.deepEqual(out.broke, ['D stuck at step 4', 'F 2 rule breaks', 'F 2 arrow reversals']);
});

test('a play that ends before the level is shown, not failed', () => {
	const out = summarize('a', start, [row('D', { reached: false }), row('F', { reached: false })]);
	assert.deepEqual(out.broke, []);
	assert.match(out.line, /level not reached/);
});

test('every report with a start gives a character the player can play', () => {
	for (const f of reportFiles(['tests/fixtures/routing-reports', 'tests/fixtures/replay'])) {
		const { start: s } = replayStart(parseReport(fs.readFileSync(f, 'utf8')), { open: 'own' });
		if (s) assert.ok(s.race && s.class && s.level > 0 && s.snap && s.snap.guide, path.basename(f));
	}
});
