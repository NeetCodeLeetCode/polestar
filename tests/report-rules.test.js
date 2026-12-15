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
// The faults of every rule but level-guide-first. The reports below come from builds before Next stop weighed the guide
// for the level, and each was past its guide's top: that rule's own tests are at the end.
const others = (text) => lintReport(text).filter((f) => f.rule !== 'level-guide-first');

test('a report with no fault breaks no rule', () => {
	assert.deepEqual(others(read('clean-start-stuck-step.txt')), []);
});

test('a pick-up guide that goes step by step, with a click in the middle, breaks no rule', () => {
	// Blackfathom Deeps' pick-up guide: the Damp Note at the entrance, its delivery at Zoram'gar, then the run.
	assert.deepEqual(others(read('blackfathom-pickup-and-turnins.txt')), []);
});

test('a flip the player made with a click is not a fault', () => {
	assert.deepEqual(others(read('next-stop-trip-flip.txt')), []);
});

test('an objective let go as a walk away 11 s after it was taken breaks no-quick-walk-away', () => {
	const faults = others(read('quick-walk-away.txt'));
	assert.equal(faults.length, 1, JSON.stringify(faults));
	assert.equal(faults[0].rule, 'no-quick-walk-away');
	assert.equal(faults[0].at, '03:36:41');
	assert.match(faults[0].msg, /11 s after it took it/);
});

test('a step the reorder handed back as a walk away and kept out for minutes while it saved over the bar breaks no-long-reorder-rest', () => {
	const faults = others(read('reorder-rested-at-camp.txt'));
	assert.equal(faults.length, 1, JSON.stringify(faults));
	assert.equal(faults[0].rule, 'no-long-reorder-rest');
	assert.equal(faults[0].at, '17:50:38');
	assert.match(faults[0].msg, /kept it out for 352 s while it still saved 21.4 s/);
});

test('a reorder rest that ends once the saving falls under the bar is no fault', () => {
	const text = read('reorder-rested-at-camp.txt').replace(/saved (21\.4|53\.5|73|80\.3)/g, 'saved 12');
	assert.deepEqual(others(text), []);
});

test('a collect line let go as a walk away 16 s after it was taken, by a build before the nearest-edge fix, breaks no-quick-walk-away', () => {
	// Build 395164b7 measured a held objective to its spot centre: at the line (walk 0 s) it still handed the line back.
	const faults = others(read('collect-line-walk-away-old-build.txt'));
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
	const faults = others(text);
	assert.deepEqual(faults.map((f) => f.rule), ['no-flip-flop'], JSON.stringify(faults));
	assert.match(faults[0].msg, /after 21 s, with no click/);
});

test('a flip slower than 30 s is no fault', () => {
	const text = read('quick-walk-away.txt')
		.replace(' · because went back to the guide: you walked away from the line, it rests', ' · because the line was done');
	assert.deepEqual(others(text), []);
});

test('the command prints nothing and exits 0 for a clean report, and 1 for a fault', () => {
	const lines = [];
	const log = console.log;
	console.log = (l) => lines.push(l);
	try {
		assert.equal(main([path.join(DIR, 'blackfathom-pickup-and-turnins.txt')]), 0);
		assert.equal(main([path.join(DIR, 'collect-line-walk-away-old-build.txt')]), 1);
	} finally {
		console.log = log;
	}
	assert.equal(lines.length, 1);
	assert.match(lines[0], /^no-quick-walk-away at 14:28:05:/);
});

test('a trip by itself 20 s after the player pressed Back, and a trip that let go and came back, break back-holds and no-trip-restart', () => {
	// The user's report of 2026-12-02 (build fd1db753b): Next stop to Mebok Mizzyrix let go of the arrow for its own
	// quest's accept and came back 7 s later; then a Back at 20:28:22 and a trip to the Festival Talespinner at 20:28:42.
	const faults = others(read('festival-trip-after-back.txt'));
	const byRule = Object.fromEntries(faults.map((f) => [f.rule, f]));
	assert.equal(faults.length, 2, JSON.stringify(faults));
	assert.equal(byRule['no-trip-restart'].at, '20:27:59');
	assert.match(byRule['no-trip-restart'].msg, /7 s later \(via objective\)/);
	assert.equal(byRule['back-holds'].at, '20:28:42');
	assert.match(byRule['back-holds'].msg, /20 s after the player pressed Back/);
});

test('above the open guide\'s top, a place in the world chosen without the guide for the level breaks level-guide-first', () => {
	// The user's report of 2026-12-02: level 29 in a guide for 24 to 27, and Next stop chose Orgrimmar.
	const faults = lintReport(read('festival-trip-after-back.txt')).filter((f) => f.rule === 'level-guide-first');
	assert.equal(faults.length, 1, JSON.stringify(faults));
	assert.match(faults[0].msg, /level 29 is past the open guide's 24 to 27, and Next stop chose Orgrimmar without weighing the guide for the level/);
});

test('a place in the world that pays 1.5 times the guide for the level keeps level-guide-first, and one that pays less breaks it', () => {
	const row = (rate) => `  2. The Barrens (the guide for your level 29; the open guide is for 24 to 27) · trip 300 s + work 2400 s = 45.0 min · 10 quests · 40.0% of a level · ${rate}% a minute · lost: 0.80 a minute against the best's 1.36 (59%)`;
	const withRow = (rate) => read('festival-trip-after-back.txt').replace(/(chosen: nothing is left to do here, so the best rate wins\n)/, `$1${row(rate)}\n`);
	assert.deepEqual(lintReport(withRow('0.80')).filter((f) => f.rule === 'level-guide-first'), []);
	const faults = lintReport(withRow('1.20')).filter((f) => f.rule === 'level-guide-first');
	assert.equal(faults.length, 1, JSON.stringify(faults));
	assert.match(faults[0].msg, /under 1.5 times the 1.2% of the guide for the level/);
});

test('the Thunder Bluff report breaks no-refusal-storm, no-quick-line-release and no-long-reorder-rest', () => {
	// The user's report of 2026-12-02 (build fd1db753b, Stonetalon, level 29): the step reorder showed Jin'Zil's hand-in
	// far off while the player was in Thunder Bluff. The arrow that takes lines was refused twice a second, the reorder
	// handed its step back as a walk away, the arrow took a hand-in in that poll and let it go a second later, then took
	// two other lines. The step stayed out for minutes while the player went there.
	const faults = others(read('stonetalon-thunder-bluff-owners.txt'));
	const byRule = Object.fromEntries(faults.map((f) => [f.rule, f]));
	assert.deepEqual(faults.map((f) => f.rule).sort(), ['no-long-reorder-rest', 'no-quick-line-release', 'no-refusal-storm'], JSON.stringify(faults));
	assert.equal(byRule['no-refusal-storm'].at, '22:13:53');
	assert.match(byRule['no-refusal-storm'].msg, /refused aim by reorder 4 times in 10 s/);
	assert.equal(byRule['no-quick-line-release'].at, '22:13:56');
	assert.match(byRule['no-quick-line-release'].msg, /1 s after it took it, because the step on screen changed/);
	assert.equal(byRule['no-long-reorder-rest'].at, '22:13:55');
});

test('two refusals, and a line let go for a step change long after it was taken, are no fault', () => {
	const text = read('stonetalon-thunder-bluff-owners.txt');
	// The two refusals at 22:13:54 gone, with their numbers: the planner asked twice.
	const lines = text.split('\n');
	const keep = [];
	for (let i = 0, drop = false; i < lines.length; i++) {
		if (/^ {2}\d/.test(lines[i])) drop = lines[i].startsWith('  22:13:54 aim aim refused');
		if (!drop) keep.push(lines[i]);
	}
	const two = keep.join('\n');
	assert.ok(!others(two).some((f) => f.rule === 'no-refusal-storm'), JSON.stringify(others(two)));
	// The hand-in taken at 22:13:50, six seconds before the release.
	const late = text.replace('  22:13:55 aim aim done quest 97538: took a line', '  22:13:50 aim aim done quest 97538: took a line');
	assert.ok(!others(late).some((f) => f.rule === 'no-quick-line-release'), JSON.stringify(others(late)));
});

test('Hearts of Zeal offered while Going, Going, Guano! sits in the log breaks no-offer-before-prerequisite', () => {
	// The user's report of 2026-12-04 (build c7a6ae877, Undercity, level 32): quest 1113 follows quest 1109, which the
	// player had just taken and not handed in. The rule reads the prerequisites from forever-db/data/quest_prereq.jsonl.
	const faults = lintReport(read('hearts-of-zeal-prerequisite-in-log.txt')).filter((f) => f.rule === 'no-offer-before-prerequisite');
	assert.equal(faults.length, 1, JSON.stringify(faults));
	assert.match(faults[0].msg, /quest 1113 is offered to take while its prerequisite 1109 is in the log, not handed in/);
});

test('a While here row offering a quest whose prerequisite sits in the log breaks no-offer-before-prerequisite (upstream 5409, 5403)', () => {
	// Two reports of 2026-12-05 (build 71309, level 53): Kharan Mighthammer (4341) offered with Dark Iron Legacy's chain
	// quest 3701 in the log, and The Final Tablets (4788) with Haze of Evil's chain quest 5065 in the log. Neither giver
	// offers the quest before the hand-in; the fork's one offer rule (Lookup.OfferBlock) shuts both.
	const kharan = lintReport(read('while-here-kharan-prerequisite-in-log.txt')).filter((f) => f.rule === 'no-offer-before-prerequisite');
	assert.equal(kharan.length, 1, JSON.stringify(kharan));
	assert.match(kharan[0].msg, /quest 4341 is offered to take while its prerequisite 3701 is in the log, not handed in/);
	const tablets = lintReport(read('while-here-final-tablets-prerequisite-in-log.txt')).filter((f) => f.rule === 'no-offer-before-prerequisite');
	assert.equal(tablets.length, 1, JSON.stringify(tablets));
	assert.match(tablets[0].msg, /quest 4788 is offered to take while its prerequisite 5065 is in the log, not handed in/);
});

test('the same offer with its prerequisite handed in breaks no rule', () => {
	const text = read('hearts-of-zeal-prerequisite-in-log.txt').replace('1109 0/1, ', '').replace('  2, 23-25,', '  2, 1109, 23-25,');
	assert.deepEqual(lintReport(text).filter((f) => f.rule === 'no-offer-before-prerequisite'), []);
});

test('auto-accept leaving Rig Wars at Nogg while a Next stop trip led the arrow there breaks auto-accept-takes-trip-quest', () => {
	// The user's report of 2026-12-04 (build c7a6ae877, Orgrimmar, level 32): the trip to Nogg for quest 2841 ended with
	// five "no accept here" lines. The rule reads the giver from forever-db/data/quest_start.jsonl.
	const faults = lintReport(read('auto-accept-trip-quest.txt')).filter((f) => f.rule === 'auto-accept-takes-trip-quest');
	assert.equal(faults.length, 5, JSON.stringify(faults));
	assert.match(faults[0].msg, /quest 2841 at Nogg \(npc 3412\) while the Next stop trip led the arrow there/);
});

test('auto-accept blaming another giver for the accept the live step lists breaks auto-accept-names-held-question', () => {
	// The user's report of 2026-12-15 (build ab780e08f8, Razorfen Downs pick-up guide): A Host of Evil (6626) sat behind an
	// unanswered group question; the old refusal said "another giver or before this step" for the step that listed it.
	const faults = lintReport(read('auto-accept-held-group-question.txt')).filter((f) => f.rule === 'auto-accept-names-held-question');
	assert.equal(faults.length, 1, JSON.stringify(faults));
	assert.match(faults[0].msg, /quest 6626 .* live step 2 lists its accept/);
	const fixed = read('auto-accept-held-group-question.txt').split("no accept here after step 2 (the guide's accept of it is at another giver or before this step)").join('held at step 2: the guide waits for your answer to its group question about this quest. Answer it in the guide window');
	assert.deepEqual(lintReport(fixed).filter((f) => f.rule === 'auto-accept-names-held-question'), []);
});

test('the same refusals with no trip to that giver break no rule', () => {
	const text = read('auto-accept-trip-quest.txt').replace('a trip: Next stop to Nogg', 'a trip: Next stop to Borstan');
	assert.deepEqual(lintReport(text).filter((f) => f.rule === 'auto-accept-takes-trip-quest'), []);
});

test("the Nogg report of 2026-12-04 parses, and a pick-up row whose own facts say the rule shuts it breaks no-offer-before-prerequisite", () => {
	// Build c7a6ae877 (level 32, Orgrimmar): Chief Engineer Scooty (2842) offered at Sovik while Rig Wars (2841) was in the log.
	// That build wrote no facts lines; a newer one writes them, as here.
	const text = read('nogg-hub-nothing-to-take.txt');
	assert.deepEqual(lintReport(text).filter((f) => f.rule === 'no-offer-before-prerequisite'), []);
	const facts = 'Offer facts, quest 2842: not taken · level 35 from 20, you are 32 · prerequisites: 2841 in the log (one of them is enough) · the rule: shut, pre · a dungeon pick-up';
	const faults = lintReport(text.replace('Errors: none', `${facts}\nErrors: none`)).filter((f) => f.rule === 'no-offer-before-prerequisite');
	assert.equal(faults.length, 1, JSON.stringify(faults));
	assert.match(faults[0].msg, /quest 2842 is offered as a dungeon pick-up while the offer rule shuts it \(pre\)/);
});

test('the arrow taking Collect Bloodbelly Fish for a quest on no guide with Autopilot on breaks autopilot-ignores-unplanned-picks', () => {
	// The user's report of 2026-12-05 (build 00b0031f5, Desolace, level 33): quest 5386, taken by hand, was on no Horde guide.
	// The 0.5 guides plan it in Dustwallow Marsh, so the report's quest is renamed to 9386, which no guide names.
	const text = read('desolace-hand-picked-quest.txt').replace(/\b5386(?=\d\d\b|\b)/g, '9386');
	const faults = lintReport(text).filter((f) => f.rule === 'autopilot-ignores-unplanned-picks');
	assert.equal(faults.length, 1, JSON.stringify(faults));
	assert.match(faults[0].msg, /quest 9386 with Autopilot on, and no guide names that quest/);
});

test('the same line for a quest a guide names, or with Autopilot off, breaks no rule', () => {
	const text = read('desolace-hand-picked-quest.txt').replace(/\b5386(?=\d\d\b|\b)/g, '9386');
	// 6143 is on the Desolace guide's route (worked at step 56): a quest a guide names.
	assert.deepEqual(lintReport(text.replace('goal 938601', 'goal 614301')).filter((f) => f.rule === 'autopilot-ignores-unplanned-picks'), []);
	assert.deepEqual(lintReport(text.replace('Autopilot: on', 'Autopilot: off')).filter((f) => f.rule === 'autopilot-ignores-unplanned-picks'), []);
});

test('an On the way row for a hand-picked quest with no "Autopilot ignores" line breaks autopilot-says-what-it-ignores', () => {
	// The user's report of 2026-12-05 (build f74a40a67, the Gnomeregan hand-in guide open): quest 535 from Tarren Mill.
	const text = read('gnomeregan-hand-picked-lookup-guide.txt');
	const faults = lintReport(text).filter((f) => f.rule === 'autopilot-says-what-it-ignores');
	assert.equal(faults.length, 1, JSON.stringify(faults));
	assert.match(faults[0].msg, /quest 535, taken by hand and off the guide/);
	// A build that applies the rule prints its line; the choice to include such quests also keeps the rule quiet.
	const said = text.replace('Autopilot: on\n', 'Autopilot: on\nAutopilot ignores: none\n');
	assert.deepEqual(lintReport(said).filter((f) => f.rule === 'autopilot-says-what-it-ignores'), []);
	assert.deepEqual(lintReport(text.replace('behavior.stepReorder=on', 'behavior.stepReorder=on behavior.handPicked=on')).filter((f) => f.rule === 'autopilot-says-what-it-ignores'), []);
});

test('the reorder showing step 43 and a placement putting step 39 back breaks reorder-view-holds', () => {
	// The user report of 2026-12-05 (build 00b0031f5, Desolace, level 33): guide step 39 to 43 by the reorder, back to 39 by
	// placeAgain 297 s later with no click, then on to 43 by the guide itself.
	const faults = lintReport(read('reorder-view-dropped-by-placement.txt')).filter((f) => f.rule === 'reorder-view-holds');
	assert.equal(faults.length, 1, JSON.stringify(faults));
	assert.match(faults[0].msg, /showed guide step 43 and 297 s later the step went back to 39/);
});

test('the reorder handing its step back itself, or a click, is not a view dropped', () => {
	const text = read('reorder-view-dropped-by-placement.txt').replace('guide step 43 to guide step 39 · the addon on its own via Core/Engine.lua:13106 < Core/Engine.lua:13303 < Core/Engine.lua:23334 placeAgain', 'guide step 43 to guide step 39 · the addon on its own via Core/Engine.lua:13106 < Core/Engine.lua:21354 plannersTick · because the reorder planner: went back to the live step');
	assert.deepEqual(lintReport(text).filter((f) => f.rule === 'reorder-view-holds'), []);
});

test('Next stop counting a Ragefire Chasm quest as field work for Undercity breaks no-dungeon-quest-as-field-work', () => {
	// The friend's report of 2026-12-05 (build 8d63a4b1d, level 13): Varimathras's hub held quest 5725, a dungeon quest. The
	// build wrote no quest ids; the fixture adds them as a newer build writes them, and keeps only the rows that matter.
	const faults = lintReport(read('undercity-dungeon-quest-trip.txt')).filter((f) => f.rule === 'no-dungeon-quest-as-field-work');
	assert.equal(faults.length, 1, JSON.stringify(faults));
	assert.match(faults[0].msg, /Undercity \(zone\) counts a dungeon's quest as field work: 5725/);
});

test('the same rows with a field quest, or with no ids, break no-dungeon-quest-as-field-work', () => {
	const text = read('undercity-dungeon-quest-trip.txt');
	assert.deepEqual(lintReport(text.replace(/ · quests 5725/g, ' · quests 99052')).filter((f) => f.rule === 'no-dungeon-quest-as-field-work'), []);
	assert.deepEqual(lintReport(text.replace(/ · quests 5725/g, '')).filter((f) => f.rule === 'no-dungeon-quest-as-field-work'), []);
});

test('quest 568 killed for and held open, named by no Shared work or On the way row, breaks started-work-is-named', () => {
	// The Stranglethorn report of 2026-12-05: Lashtail Raptors 3/15 for quest 568, the 27th of 32 log quests.
	const faults = lintReport(read('stv-started-raptors-no-row.txt')).filter((f) => f.rule === 'started-work-is-named');
	assert.equal(faults.length, 1, JSON.stringify(faults));
	assert.equal(faults[0].at, '14:44:09');
	assert.match(faults[0].msg, /quest 568 shows kill or item progress/);
	// A row for it, or a report of a build with no Shared work part, is no fault.
	const row = read('stv-started-raptors-no-row.txt').replace('  quest 509 objective 1', '  quest 568 objective 1 · Lashtail Raptor, 12 left · shown, on the way now\n  quest 509 objective 1');
	assert.deepEqual(lintReport(row).filter((f) => f.rule === 'started-work-is-named'), []);
	assert.deepEqual(lintReport(read('stv-started-raptors-no-row.txt').replace(/^Shared work:.*$/m, 'Shared: none')).filter((f) => f.rule === 'started-work-is-named'), []);
});

test('a line of the step the player went back from, held back as the reorder\'s own while the reorder rests it, breaks reorder-owns-only-what-it-shows', () => {
	// The report of 2026-12-08 (Desolace, build 96e5f0cce4): the satyrs of guide step 34, the arrow back at the demon mine.
	const faults = others(read('reorder-step-picked-back-no-lead.txt'));
	assert.equal(faults.length, 1, JSON.stringify(faults));
	assert.equal(faults[0].rule, 'reorder-owns-only-what-it-shows');
	assert.match(faults[0].msg, /quest 97265 .* guide step 34/);
});

test('the same report with the line not held back, or with no pick of the step, breaks no rule', () => {
	const text = read('reorder-step-picked-back-no-lead.txt');
	assert.deepEqual(others(text.replace(', which the step reorder owns', '')), []);
	assert.deepEqual(others(text.replace('you picked a step: guide step 34', 'you picked a step: guide step 35')), []);
});

test('the route still on the Grom\'gol zeppelin with the player at Orgrimmar\'s gate breaks ride-ends-when-off', () => {
	// The user's report of 2026-12-10 (build e82b9184a8): off the zeppelin before its tower, 242 yd from it.
	// That build also wrote "the guide moved to step nil" (report-says-no-nil, the Scarlet Monastery report's fault).
	const faults = lintReport(read('zeppelin-off-at-orgrimmar-gate.txt')).filter((f) => f.rule !== 'report-says-no-nil');
	assert.deepEqual(faults.map((f) => f.rule), ['ride-ends-when-off']);
	assert.match(faults[0].msg, /stays on "Take the zeppelin to Orgrimmar" with the player in Orgrimmar, Orgrimmar, 242 yd from its dock/);
});

test('the same ride with the player within its arrival reach, or still out over the sea, breaks no ride-ends-when-off', () => {
	const text = read('zeppelin-off-at-orgrimmar-gate.txt');
	const rule = (t) => lintReport(t).filter((f) => f.rule === 'ride-ends-when-off');
	assert.deepEqual(rule(text.replace('instruction · 242 yd', 'instruction · 90 yd')), []);
	assert.deepEqual(rule(text.replace('Where: Orgrimmar, Orgrimmar', 'Where: Durotar, The Great Sea')), []);
});

// The user's report of 2026-12-10 (build 5db3e6e767, Undercity, the Scarlet Monastery pick-up guide open, Autopilot on).
test('the Scarlet Monastery report breaks report-says-no-nil, row-reason-fits-its-kind and login-frame-not-the-load, and nothing else', () => {
	const faults = lintReport(read('scarlet-monastery-closed-tab.txt')).filter((f) => f.rule !== 'level-guide-first');
	assert.deepEqual(faults.map((f) => `${f.rule} ${f.at}`), [
		'report-says-no-nil 21:24:53',
		'report-says-no-nil 21:46:58',
		'report-says-no-nil 22:18:18',
		'row-reason-fits-its-kind null',
		'login-frame-not-the-load null',
	]);
	assert.match(faults[3].msg, /quest 1113 \(turnin\) says "a kind it does not take"/);
});

test('the same report as the fixed build writes it breaks none of the three', () => {
	const fixed = read('scarlet-monastery-closed-tab.txt')
		.replace(/you opened guide nil by hand\. The route's own next guide is none\. The route keeps the guide you opened\. · you \(a click\) via (\S+ < \S+ CloseTab < UI)/, 'you closed guide lookup/pickup/scarlet-monastery by hand. No guide is open now, so the arrow has no guide goal until you open one. · you (a click) via $1')
		.replace(/you opened guide nil by hand\. The route's own next guide is none\. The route keeps the guide you opened\./, 'you opened guide lookup/pickup/scarlet-monastery by hand, with no guide open before. The route keeps the guide you opened.')
		.replace('the guide moved to step nil', 'the guide moved to no step')
		.replace('the arrow is not on it: it did not weigh this line in its last poll (a kind it does not take)', 'the arrow is not on it: it takes no line by itself: the guide open is not a leveling guide, and with Autopilot on such a guide keeps its own way')
		.replace('Lua 1081.0 MB -> 1305.2 MB', 'Lua 1081.0 MB -> 1305.2 MB · loading screen frame 7.3 s, not counted');
	const rules = ['report-says-no-nil', 'row-reason-fits-its-kind', 'login-frame-not-the-load'];
	assert.deepEqual(lintReport(fixed).filter((f) => rules.includes(f.rule)), []);
});
