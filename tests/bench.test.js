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
	assert.match(quiet.markdown, /No rule broken and no limit passed/);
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
	assert.equal(cli.setLua('behavior.whileHereAim=true'), 'Polestar.Set("behavior.whileHereAim", true); stub.advance(0.6)');
	assert.equal(cli.setLua('behavior.whileHereRadius=100'), 'Polestar.Set("behavior.whileHereRadius", 100); stub.advance(0.6)');
	assert.equal(cli.setLua('nav.routeStyle=fast'), 'Polestar.Set("nav.routeStyle", "fast"); stub.advance(0.6)');
	assert.throws(() => cli.setLua('nonsense'), /key=value/);
});
