'use strict';
// tools/bench.js and tools/lib/bench.js (docs/BENCH.md): the compare, the baseline text, the first divergence of two
// arrow logs and the Lua of a what-if, on small rows. The benchmark itself is rust/.../engine-bench.rs.
const test = require('node:test');
const assert = require('node:assert/strict');
const bench = require('../tools/lib/bench');
const cli = require('../tools/bench');

const row = (o) => ({ name: 'orc-warrior-1', kind: 'fresh', seed: 1, arm: 'F', target: 10, reached: true, seconds: 1000, xp: 5000, yards: 8000, back: 100, passedNever: 2, reversals: 0, stuck: false, breaks: 0, ...o });

test('a run that is slower than its base shows as a ratio above 1, and a faster one below', () => {
	const c = bench.compare([row({}), row({ seed: 2 })], [row({ seconds: 1100 }), row({ seed: 2, seconds: 1000 })]);
	assert.equal(c.scenarios.length, 1);
	assert.equal(c.scenarios[0].seeds, 2);
	assert.ok(Math.abs(c.scenarios[0].ratio - 1.05) < 1e-9, 'the median of 1.1 and 1.0');
	assert.equal(c.scenarios[0].best, 1);
	assert.equal(c.scenarios[0].worst, 1.1);
});

test('a limit that is passed is a warning, and the table names it', () => {
	const c = bench.compare([row({})], [row({ seconds: 1100 })]);
	assert.equal(c.failures.length, 0);
	assert.equal(c.warnings.length, 2, 'the mode median and the scenario');
	assert.match(c.markdown, /\+10\.0%/);
	const quiet = bench.compare([row({})], [row({ seconds: 1003 })]);
	assert.deepEqual(quiet.warnings, []);
	assert.match(quiet.markdown, /No rule broken, no run missing and no limit passed/);
});

test('a limit can be moved', () => {
	const c = bench.compare([row({})], [row({ seconds: 1100 })], { median: 20, scenario: 20 });
	assert.deepEqual(c.warnings, []);
});

test('a rule that the head breaks and the base kept is a failure, but a rule the base broke too is not', () => {
	const bad = bench.compare([row({})], [row({ stuck: true, stuckAt: 400 })]);
	assert.deepEqual(bad.failures, ['orc-warrior-1|fresh|1|F: stuck at 400']);
	const both = bench.compare([row({ reversals: 2 })], [row({ reversals: 2 })]);
	assert.deepEqual(both.failures, []);
	const more = bench.compare([row({})], [row({ reversals: 2, breaks: 1 })]);
	assert.equal(more.failures.length, 1);
	assert.match(more.failures[0], /1 rule break, 2 arrow reversals/);
});

test('a run that did not reach its level is judged by the XP it had at the cap', () => {
	const c = bench.compare([row({ reached: false, seconds: 7200, xp: 4000 })], [row({ reached: false, seconds: 7200, xp: 5000 })]);
	assert.ok(Math.abs(c.scenarios[0].ratio - 0.8) < 1e-9, 'more XP is faster');
	assert.equal(c.scenarios[0].capped, 1);
	assert.match(c.markdown, / xp \|/);
});

test('runs in one file and not in the other are listed and not compared', () => {
	const c = bench.compare([row({}), row({ seed: 2 })], [row({}), row({ seed: 3 })]);
	assert.equal(c.scenarios[0].seeds, 1);
	assert.equal(c.missing.length, 2);
});

test('the modes are compared one by one', () => {
	const c = bench.compare([row({ arm: 'D' }), row({ arm: 'L' })], [row({ arm: 'D', seconds: 900 }), row({ arm: 'L', seconds: 1200 })]);
	assert.deepEqual(c.modes.map((m) => [m.arm, m.faster, m.slower]), [['D', 1, 0], ['L', 0, 1]]);
});

test('the baseline text keeps the plain fields, one run a line, and reads back', () => {
	const text = bench.baselineText([row({ cpuMax: 0.2, mem: 5, buckets: { walk: 1 }, arrowLog: [{ t: 1 }] })]);
	assert.doesNotMatch(text, /cpuMax|mem|buckets|arrowLog/);
	const back = bench.parse(text);
	assert.equal(back.length, 1);
	assert.equal(back[0].seconds, 1000);
	assert.equal(text.split('\n').filter((l) => l.startsWith('\t')).length, 1);
	assert.equal(bench.parse(JSON.stringify(row({})) + '\n' + JSON.stringify(row({ seed: 2 })) + '\n').length, 2);
});

const stop = (key, quest, extra = {}) => ({ t: 10, key, kind: 'accept', quest, level: 3, ...extra });

test('the first divergence is the first change of the arrow that is not the same, with both reasons', () => {
	const a = row({ arrowLog: [stop('1:1', 5), stop('1:2', 6), stop('2:1', 7, { from: 'guide', who: 'guide', why: 'next goal' })], levelAt: [0, 0, 100, 200] });
	const b = row({ arm: 'L', seconds: 900, arrowLog: [stop('1:1', 5), stop('1:2', 6), stop('3:1', 9, { from: 'auto', who: 'live', why: 'best order' })], levelAt: [0, 0, 100, 150] });
	const d = bench.diverge(a, b);
	assert.equal(d.index, 2);
	assert.equal(d.a.quest, 7);
	assert.equal(d.b.quest, 9);
	const text = bench.divergeText(a, b);
	assert.match(text, /part at change 3/);
	assert.match(text, /live: best order/);
	assert.match(text, /guide: next goal/);
	assert.match(text, /level 4: 200, 150, -25\.0%/);
});

test('two runs that go to the same places have no divergence, and a missing log is said', () => {
	const log = [stop('1:1', 5), stop('1:2', 6)];
	assert.equal(bench.diverge(row({ arrowLog: log }), row({ arrowLog: [...log] })), null);
	assert.match(bench.divergeText(row({ arrowLog: log }), row({ arrowLog: [...log] })), /same places/);
	assert.match(bench.divergeText(row({}), row({})), /--trace/);
});

test('a log that ends early diverges where it ends', () => {
	const d = bench.diverge(row({ arrowLog: [stop('1:1', 5), stop('1:2', 6)] }), row({ arrowLog: [stop('1:1', 5)] }));
	assert.equal(d.index, 1);
	assert.equal(d.b, null);
});

test('a what-if setting becomes Lua with the right literal', () => {
	assert.equal(cli.setLua('behavior.whileHereAim=true'), 'HopHopQuest.Set("behavior.whileHereAim", true); stub.advance(0.6)');
	assert.equal(cli.setLua('behavior.whileHereRadius=100'), 'HopHopQuest.Set("behavior.whileHereRadius", 100); stub.advance(0.6)');
	assert.equal(cli.setLua('nav.routeStyle=fast'), 'HopHopQuest.Set("nav.routeStyle", "fast"); stub.advance(0.6)');
	assert.throws(() => cli.setLua('nonsense'), /key=value/);
});

test('the scorecard compares each fork mode with upstream and leaves out a pair it has no rows for', () => {
	const rows = [
		row({ arm: 'UD', seconds: 1000 }),
		row({ arm: 'D', seconds: 1000 }), row({ arm: 'F', seconds: 900 }), row({ arm: 'L', seconds: 855 }),
		row({ kind: 'returning', name: 'gnome-warlock-34', arm: 'UD', seconds: 2000 }), row({ kind: 'returning', name: 'gnome-warlock-34', arm: 'L', seconds: 1800 }),
	];
	const card = bench.scorecard(rows);
	const by = Object.fromEntries(card.pairs.map((p) => [p.headArm, p]));
	assert.ok(Math.abs(by.D.median - 1) < 1e-9);
	assert.ok(Math.abs(by.F.median - 0.9) < 1e-9);
	assert.ok(Math.abs(by.L.kinds.returning - 0.9) < 1e-9);
	assert.equal(by.L.kinds.fresh, 0.855);
	assert.equal(by.O, undefined, 'no O rows: no row in the table');
	assert.match(card.markdown, /Fork defaults against upstream \| 1 \| \+0\.0%/);
});

test('a run that reached its level against one that did not is judged by the seconds, not the XP', () => {
	const c = bench.compare([row({ seconds: 600 })], [row({ reached: false, seconds: 7200, xp: 5000 })]);
	assert.ok(c.scenarios[0].ratio > 11, `${c.scenarios[0].ratio}`);
	assert.equal(c.warnings.length, 2);
});

test('a head with no runs, or without a run the base has in a mode it played, fails; --allow-missing only lists it', () => {
	assert.deepEqual(bench.compare([row({})], []).failures.includes('the head has no runs'), true);
	const gone = bench.compare([row({}), row({ seed: 2 })], [row({})]);
	assert.deepEqual(gone.failures, ['orc-warrior-1|fresh|2|F (not in the head)']);
	const soft = bench.compare([row({}), row({ seed: 2 })], [row({})], { allowMissing: true });
	assert.deepEqual(soft.failures, []);
	assert.equal(soft.missing.length, 1);
});

test('a rule that both runs break the same way is not a failure, but a worse count is', () => {
	const same = bench.compare([row({ stuck: true, stuckAt: 400, breaks: 3 })], [row({ stuck: true, stuckAt: 412, breaks: 3 })]);
	assert.deepEqual(same.failures, []);
	const fewer = bench.compare([row({ breaks: 3 })], [row({ breaks: 1 })]);
	assert.deepEqual(fewer.failures, []);
	const worse = bench.compare([row({ breaks: 1 })], [row({ breaks: 2 })]);
	assert.equal(worse.failures.length, 1);
	assert.deepEqual(bench.newBreaksOf(row({ stuck: true, reversals: 3 })), ['stuck at ?', '3 arrow reversals']);
	assert.deepEqual(bench.newBreaksOf(row({})), []);
});

test('a mode the head did not play is not listed as missing from it', () => {
	const c = bench.compare([row({ arm: 'D' }), row({ arm: 'O' }), row({ arm: 'UD' })], [row({ arm: 'D' })]);
	assert.deepEqual(c.missing, []);
	const gone = bench.compare([row({ arm: 'D' }), row({ arm: 'D', seed: 2 })], [row({ arm: 'D' })]);
	assert.equal(gone.missing.length, 1);
});
