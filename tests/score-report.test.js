'use strict';
// The routing report reader and scorecard (tools/lib/routing-report.js, tools/lib/report-score.js,
// tools/score-report.js) on two real pasted reports in tests/fixtures/routing-reports/, and on small
// edits of them. Plain Node: no Lua, no game data.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { parseReport, clockSeconds, agoSeconds } = require('../tools/lib/routing-report');
const { scoreReport, formatCard, readLog, appendEntry, makeEntry, rollup, formatHistory } = require('../tools/lib/report-score');
const { main, parseArgs } = require('../tools/score-report');

const DIR = path.join(__dirname, 'fixtures', 'routing-reports');
const read = (name) => fs.readFileSync(path.join(DIR, name), 'utf8');
const STUCK = read('clean-start-stuck-step.txt');
const TRIP = read('next-stop-trip-flip.txt');

test('clock and age text read as seconds', () => {
	assert.equal(clockSeconds('7:41'), 461);
	assert.equal(clockSeconds('1:02:03'), 3723);
	assert.equal(clockSeconds('x'), null);
	assert.equal(agoSeconds('92 s ago'), 92);
	assert.equal(agoSeconds('5:12 ago'), 312);
	assert.equal(agoSeconds('just now'), 0);
	assert.equal(agoSeconds('later'), null);
});

test('the reader gets the character, guide, step and arrow', () => {
	const r = parseReport(TRIP);
	assert.deepEqual(r.who, { race: 'Tauren', class: 'Druid', level: 25, levelPct: 73, faction: 'Horde' });
	assert.equal(r.guide.key, 'forever/horde/05-stonetalon-mountains');
	assert.equal(r.build.client, '1.60.1 (71139)');
	assert.deepEqual([r.step.n, r.step.of, r.step.guideStep], [2, 27, 3]);
	assert.equal(r.arrow.none, false);
	assert.equal(r.arrow.farther, 429);
	assert.equal(r.guideGoal.seconds, 362);
	assert.equal(r.trip.seconds, 791);
	assert.equal(r.changes.arrow.length, 4);
	assert.deepEqual(r.changes.arrow.map((c) => [c.kind, c.who]), [['guide', 'addon'], ['objective', 'addon'], ['guide', 'addon'], ['trip', 'you']]);
	assert.equal(r.reportAt - r.changes.arrow[3].at, 9);
});

test('the reader gets the Next stop list and the Course decisions', () => {
	const r = parseReport(TRIP);
	const w = r.nextStop.weighed;
	assert.equal(w.ranked, 14);
	assert.equal(w.places[0].name, 'Ashenvale');
	assert.equal(w.places[0].rate, 1.38);
	assert.equal(w.places[2].zone, 'Thousand Needles');
	assert.deepEqual(r.nextStop.guideCheck, { seconds: 362, quiet: 300 });
	assert.equal(r.course.past, true);
	const kept = r.course.decisions.filter((d) => d.kept);
	assert.equal(kept.length, 7);
	assert.equal(kept[0].polls, 62);
});

test('the reader drops words around the report and a line cut by the game', () => {
	const r = parseReport(`here is my report\n${STUCK}\nlooks like the step is done`);
	assert.equal(r.title, 'HopHopQuest routing report');
	assert.equal(r.log.length, 5);
	assert.equal(r.errors.count, 0);
	assert.equal(r.questLog.used, 20);
	assert.equal(r.questLog.cut, true);
});

test('a report with nothing in it reads as empty, not as an error', () => {
	const r = parseReport('hello');
	assert.equal(r.who, null);
	assert.deepEqual(r.changes.arrow, []);
	const { card } = scoreReport('hello');
	assert.equal(card.arrow.changes, 0);
	assert.deepEqual(card.held, []);
});

test('the scorecard of the trip report counts the flip and the time off the guide', () => {
	const { card } = scoreReport(TRIP, { build: 'abc1234' });
	assert.equal(card.build, 'abc1234');
	assert.deepEqual(card.arrow.byWho, { you: 1, addon: 3, other: 0 });
	assert.deepEqual(card.arrow.byKind, { guide: 2, objective: 1, trip: 1 });
	assert.equal(card.arrow.flips, 1);
	assert.deepEqual(card.arrow.flipList[0], { at: '03:36:49', seconds: 56, via: 'objective', by: 'addon' });
	assert.equal(card.arrow.coveredSeconds, 87);
	assert.equal(card.arrow.offGuideByAddonSeconds, 55);
	assert.equal(card.arrow.offGuideByYouSeconds, 9);
	assert.equal(card.arrow.offGuideSeconds, 64);
	assert.equal(card.arrow.fartherNowSeconds, 429);
});

test('a Next stop trip is worse when it is farther on the same map, or farther while the guide fits', () => {
	const same = scoreReport(TRIP).card.nextStop;
	assert.equal(same.choice, 'Ashenvale');
	assert.equal(same.extraSeconds, 429);
	assert.equal(same.guidePast, true);
	assert.equal(same.sameMapAsGuide, true);
	assert.equal(same.worseThanGuide, true);
	assert.equal(same.margin, 1.08);
	assert.ok(scoreReport(TRIP).card.flags.some((f) => /Next stop trip is 429 s farther than the guide's goal on the same map/.test(f)));
	// The guide is past and its goal is on another map: the trip is no loss.
	const elsewhere = TRIP.replace('Go to The road north to Splintertree Post · Ashenvale (map 1440 @71.10,68.10)', 'Go to X · Ashenvale (map 1411 @71.10,68.10)');
	assert.equal(scoreReport(elsewhere).card.nextStop.worseThanGuide, false);
	// The guide still fits the level and its goal is on another map: the trip is a loss.
	const fits = elsewhere.replace('is past at level 25', 'covers level 25');
	assert.equal(scoreReport(fits).card.nextStop.worseThanGuide, true);
	assert.ok(scoreReport(fits).card.flags.some((f) => /429 s farther than the guide's goal, which still fits/.test(f)));
});

test('the scorecard of the first report holds the done step', () => {
	const { card } = scoreReport(STUCK);
	assert.equal(card.arrow.changes, 0);
	assert.equal(card.arrow.flips, 0);
	assert.equal(card.arrow.noArrowNow, true);
	const kinds = card.held.map((h) => h.kind);
	assert.ok(kinds.includes('step-done-not-advancing'));
	assert.ok(kinds.includes('no-progress'));
	assert.ok(kinds.includes('kept'));
	assert.equal(card.held.find((h) => h.kind === 'step-done-not-advancing').sinceStepChangeSeconds, 10);
	assert.deepEqual(card.moved.guide, { you: 1, addon: 0, other: 0 });
	assert.equal(card.errors.lua, 0);
	assert.equal(card.errors.logWarnings, 3);
	assert.ok(card.flags.some((f) => /step 1 is done but does not advance/.test(f)));
});

test('idle Course decisions are not holds', () => {
	const kinds = scoreReport(TRIP).card.held.map((h) => h.reason).filter(Boolean);
	assert.ok(!kinds.some((k) => /no objective lines|fewer than two steps|in combat/.test(k)));
});

test('an arrow that went A to B to C is no flip', () => {
	const edited = TRIP.replace(/ {2}03:36:49 \(31 s ago\) · the guide's own next goal · Go to The road north to Splintertree Post/, '  03:36:49 (31 s ago) · the guide\'s own next goal · Go to Somewhere else');
	assert.equal(scoreReport(edited).card.arrow.flips, 0);
});

test('an entry with no arrow ends a target and is no flip', () => {
	const text = `HopHopQuest routing report
Arrow changes, oldest first (the last 16 kept):
  10:00:00 (30 s ago) · the guide's own next goal · Go to A · Zone (map 1 @1.00,1.00 live) · step 1 goal 1 · set by the addon on its own via x
  10:00:10 (20 s ago) · no arrow · set by the addon on its own via x
  10:00:20 (10 s ago) · the guide's own next goal · Go to A · Zone (map 1 @1.00,1.00 live) · step 1 goal 1 · set by the addon on its own via x
Arrow target: A · 100 yd straight, 20 s (0:20) by the travel planner`;
	const { card } = scoreReport(text);
	assert.equal(card.arrow.flips, 0);
	assert.deepEqual(card.arrow.byKind, { guide: 2, none: 1 });
	assert.equal(card.arrow.onGuideSeconds, 20);
	assert.equal(card.arrow.offGuideSeconds, 0);
});

test('a time past midnight stays in order', () => {
	const text = `HopHopQuest routing report
Arrow changes, oldest first (the last 16 kept):
  23:59:50 (30 s ago) · the guide's own next goal · Go to A · Zone (map 1 @1.00,1.00 live) · step 1 goal 1 · set by the addon on its own via x
  00:00:10 (10 s ago) · a trip: Next stop to B · B · Zone (map 1 @2.00,2.00 live) · step 1 · set by you (a click) via x
Arrow target: B · 100 yd straight, 20 s (0:20) by the travel planner`;
	const { card } = scoreReport(text);
	assert.equal(card.arrow.coveredSeconds, 30);
	assert.equal(card.arrow.onGuideSeconds, 20);
	assert.equal(card.arrow.offGuideByYouSeconds, 10);
});

test('the card text names the numbers', () => {
	const { id, card } = scoreReport(TRIP, { build: 'abc1234' });
	const text = formatCard(card, id).join('\n');
	assert.match(text, /build abc1234/);
	assert.match(text, /Flips: 1/);
	assert.match(text, /addon 55 s, you 9 s/);
	assert.match(text, /\+429 s/);
	assert.match(text, /Missing from the report: .*finished quests/);
	assert.doesNotMatch(text, /arrow ended|XP events/);
});

test('without a build the card says what is missing', () => {
	const { card } = scoreReport(TRIP);
	assert.equal(card.build, 'unknown');
	assert.ok(card.missing.some((m) => m.field === 'build hash'));
	assert.ok(!scoreReport(TRIP, { build: 'abc1234' }).card.missing.some((m) => m.field === 'build hash'));
});

test('the same report has the same id, and a changed one has another', () => {
	assert.equal(scoreReport(TRIP).id, scoreReport(`words\n${TRIP}\nmore words`).id);
	assert.notEqual(scoreReport(TRIP).id, scoreReport(STUCK).id);
});

test('the running log skips a report it holds under the same build', () => {
	const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'scorecard-'));
	try {
		const file = path.join(dir, 'sub', 'scorecards.jsonl');
		const now = '2026-11-29T12:00:00.000Z';
		const entry = (text, build) => makeEntry(scoreReport(text, { build }), { now });
		assert.equal(appendEntry(file, entry(TRIP, 'aaa1111')), true);
		assert.equal(appendEntry(file, entry(TRIP, 'aaa1111')), false);
		assert.equal(appendEntry(file, entry(TRIP, 'bbb2222')), true);
		assert.equal(appendEntry(file, entry(STUCK, 'bbb2222')), true);
		const log = readLog(file);
		assert.equal(log.length, 3);
		const totals = rollup(log);
		assert.deepEqual(totals.map((t) => [t.build, t.reports, t.flips]), [['aaa1111', 1, 1], ['bbb2222', 2, 1]]);
		const page = formatHistory(log);
		assert.match(page, /\| aaa1111 \| 1 \| 4 \| 1 \|/);
		assert.match(page, /2026-11-29 12:00/);
	} finally {
		fs.rmSync(dir, { recursive: true, force: true });
	}
});

test('the command prints a card, adds to the log and writes the page', () => {
	const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'scorecard-'));
	try {
		const out = [];
		const io = { out: (s) => out.push(s), read: (f) => fs.readFileSync(f, 'utf8') };
		const log = path.join(dir, 'log.jsonl');
		const md = path.join(dir, 'log.md');
		const code = main([path.join(DIR, 'next-stop-trip-flip.txt'), '--build', 'abc1234', '--log', log, '--md', md, '--label', 'test', '--now', '2026-11-29T12:00:00Z'], io);
		assert.equal(code, 0);
		assert.match(out.join('\n'), /Scorecard .* build abc1234/);
		assert.match(out.join('\n'), /Added to/);
		assert.equal(readLog(log)[0].label, 'test');
		assert.match(fs.readFileSync(md, 'utf8'), /# Routing scorecards/);
		out.length = 0;
		main([path.join(DIR, 'next-stop-trip-flip.txt'), '--build', 'abc1234', '--log', log], io);
		assert.match(out.join('\n'), /Already in/);
		out.length = 0;
		main(['--history', log], io);
		assert.match(out.join('\n'), /## By build/);
		out.length = 0;
		main([path.join(DIR, 'clean-start-stuck-step.txt'), '--json'], io);
		assert.equal(JSON.parse(out[0]).card.build, 'unknown');
	} finally {
		fs.rmSync(dir, { recursive: true, force: true });
	}
});

test('the command refuses a bad option and a build with spaces', () => {
	assert.throws(() => parseArgs(['--nope']), /unknown option/);
	assert.throws(() => parseArgs(['--build']), /needs a value/);
	assert.throws(() => parseArgs(['--build', 'two words']), /commit hash/);
	const out = [];
	assert.equal(main([], { out: (s) => out.push(s), read: () => '' }), 1);
	assert.match(out[0], /usage/);
});

test('a step change with a reason after who still counts for who, and Autopilot reads as the old Fastest XP', () => {
	const text = STUCK.replace(/\n(Step changes, oldest first[^\n]*\n)/, (m, head) => `\n${head}  17:38:56 (6 s ago) · forever/horde/06-hillsbrad-foothills: guide step 1 to guide step 3 · you (a click) via Core/Engine.lua:20661 ResetProgress · because Reset everything: the guide was placed again\n  17:38:57 (5 s ago) · forever/horde/06-hillsbrad-foothills: guide step 3 to guide step 4 · the addon on its own via Core/Engine.lua:11888 · because the reorder planner: showing the step that walks least\n`)
		.replace(/Fastest XP (on|off)/, 'Autopilot $1');
	const r = parseReport(text);
	assert.deepEqual(r.changes.step.slice(0, 2).map((c) => c.who), ['you', 'addon']);
	assert.equal(r.nextStop.fastestXp, /Autopilot on/.test(text));
});

test('the reader keeps dungeon and stay rows of the Next stop list, and reads a single XP event', () => {
	const dungeon = '  15. Deadmines (dungeon) \u00b7 trip 300 s + work 600 s = 15.0 min \u00b7 4 quests \u00b7 10.0% of a level \u00b7 0.67% a minute \u00b7 lost: 0.67 a minute against the best\'s 1.38 (49%)';
	const stay = '  16. Ashenvale (zone) \u00b7 trip 0 s + work 600 s = 10.0 min \u00b7 4 quests \u00b7 9.0% of a level \u00b7 0.90% a minute \u00b7 stay: pays 0.90 a minute; the best other place needs 1.5 times that (1.35 a minute) to pull you away';
	const text = TRIP.replace(/(\n {2}1\. Ashenvale[^\n]*)/, `$1\n${dungeon}\n${stay}`)
		.replace('0 XP events heard this session', '1 XP event heard this session');
	const r = parseReport(text);
	const places = r.nextStop.weighed.places;
	const d = places.find((p) => p.name === 'Deadmines');
	assert.deepEqual([d.type, d.outcome, d.quests], ['dungeon', 'lost', 4]);
	const st = places.find((p) => p.outcome === 'stay');
	assert.equal(st.rate, 0.9);
	assert.equal(r.xpEvents, 1);
});
