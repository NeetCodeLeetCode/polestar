'use strict';
// tools/lib/replay.js and tools/replay-report.js (docs/BENCH.md, Replay): the start that a pasted routing report makes
// for the simulator. The replay itself is rust/.../engine-bench.rs and needs a built test binary.
const test = require('node:test');
const assert = require('node:assert/strict');
const { parseReport } = require('../tools/lib/routing-report');
const { replayStart, levelXp, raceOf } = require('../tools/lib/replay');
const { table } = require('../tools/replay-report');

const report = (o = {}) => [
	'HopHopQuest routing report',
	'HopHopQuest 0.4.3.1 Beta · client 1.60.1 (71139) · enUS',
	...(o.stamp === false ? [] : ['Build stamp: 0628446bf']),
	...(o.finished === false ? ['Finished quests: not available from the game'] : ['Finished quests: 9 · ids and ranges', '  1-5, 9, 12-14']),
	`${o.who || 'Gnome Warlock'} · level ${o.level || 34} (${o.pct == null ? 50 : o.pct}%) · Alliance`,
	'Guide: Hillsbrad Foothills (forever/alliance/30-40/01-hillsbrad-foothills) · pack HopHopQuest Guides',
	'Where: Southshore · map 1424 @51.24,58.78 live · height zero',
	'Quest log 3/40: 303 0/15, 559 done, 600 2/5',
].join('\n');

test('a report makes a start with the character, its finished quests, its log and its place', () => {
	const { start, problems } = replayStart(parseReport(report()));
	assert.deepEqual(problems, []);
	assert.equal(start.race, 'Gnome');
	assert.equal(start.class, 'WARLOCK');
	assert.equal(start.level, 34);
	assert.equal(start.name, 'replay-gnome-warlock-34');
	assert.deepEqual(start.snap.done, [1, 2, 3, 4, 5, 9, 12, 13, 14]);
	assert.equal(start.snap.guide, 'forever/alliance/30-40/01-hillsbrad-foothills');
	assert.deepEqual([start.snap.map, start.snap.x, start.snap.y], [1424, 51.24, 58.78]);
	assert.deepEqual(start.snap.log.map((e) => [e.q, e.lines[0].slice(0, 2)]), [[303, [0, 15]], [559, [1, 1]], [600, [2, 5]]]);
});

test('the XP bar comes from the addon table, at the level and share the report gives', () => {
	assert.equal(levelXp()[33], 62800, 'level 34 needs 62800 XP');
	const { start } = replayStart(parseReport(report({ pct: 25 })));
	assert.equal(start.snap.xpMax, 62800);
	assert.equal(start.snap.xp, 15700);
});

test('a report without the list of finished quests cannot be replayed, and says why', () => {
	const r = replayStart(parseReport(report({ finished: false })));
	assert.equal(r.start, null);
	assert.match(r.problems.join(' '), /no finished quests/);
});

test('a race with a space is read, and a class the simulator does not play is a problem', () => {
	assert.equal(raceOf('Night Elf'), 'NightElf');
	assert.equal(replayStart(parseReport(report({ who: 'Night Elf Rogue' }))).start.race, 'NightElf');
	const r = replayStart(parseReport(report({ who: 'Human Death Knight' })));
	assert.equal(r.start, null);
	assert.match(r.problems.join(' '), /class/);
});

test('what the report cannot say is listed, and a report with no build is told', () => {
	const { notes } = replayStart(parseReport(report({ stamp: false })));
	assert.ok(notes.some((n) => /names no build/.test(n)));
	assert.ok(notes.some((n) => /hearthstone/.test(n)));
});

test('the table gives each mode against the guide order', () => {
	const row = (arm, seconds) => ({ arm, level: 37, reached: true, seconds, xp: 1, yards: 100, back: 5, reversals: 0 });
	const text = table([row('D', 1000), row('F', 900)]);
	assert.match(text, /\| D \| 37 \| 1000 \| - \|/);
	assert.match(text, /\| F \| 37 \| 900 \| -10\.0% \|/);
});
