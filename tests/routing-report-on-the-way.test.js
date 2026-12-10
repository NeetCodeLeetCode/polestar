'use strict';
// The routing report's "On the way" section (addon/HopHopQuest/UI/RoutingReportOnTheWay.lua, fork): how many While
// you're here candidates come from steps the route passed, with their quest ids and the two switches, and the XP the
// quest of the line the arrow holds opens (ChainValue.Of). Against the real Core, Theme and UI and the fakes of
// tests/lua/stub_ui.lua: uistub's Engine is a fake, so the test gives it the candidates and the held line.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

const FILES = ['Core/Core.xml', 'Theme/Theme.xml', 'UI/UI.xml'];

function report(setup) {
	const [out] = runAddon({
		stubs: ['stub_ui.lua'],
		addons: [{ name: 'HopHopQuest', files: FILES }],
		script: `uistub.install()
stub.login()
uistub.setGuide(uistub.elwynn, 3)
local E = HopHopQuest.Engine
E.RoutingState = function()
	return { reorder = { on = false, live = 3, take = 20, switch = 30, release = 5 },
		aim = { on = true, limit = 15, trigger = 3, release = 1.5, margin = 1.3, free = 3, held = HELD }, arrowFrom = HELD and "auto" or "guide" }
end
E.GetWhileHereCandidates = function() return CANDIDATES end
E.GetGuide = function() return { id = "test/barrens", steps = {} } end
HopHopQuest.ChainValue.Of = function(q, level, g) return q == 844 and g.id == "test/barrens" and 6620 or 0, q == 844 and 7 or 0 end
${setup}
emit({ lines = LINES or HopHopQuest.UI.RoutingReport.Lines(), after = HopHopQuest.UI.RoutingReport.Lines() })`,
	}).emitted;
	report.after = out.after;
	return out.lines;
}

const CANDIDATES = `CANDIDATES = {
	{ step = 9, index = 1, kind = "work", left = 2, quest = 888, passed = true },
	{ step = 12, index = 1, kind = "work", left = 1, quest = 899 },
	{ step = 14, index = 2, kind = "turnin", left = 0, quest = 905 },
}`;

test('the report counts the candidates from steps the route passed, with their quests and the switches', () => {
	const lines = report(CANDIDATES);
	const line = lines.find((l) => l.startsWith('On the way: '));
	assert.equal(line, 'On the way: 3 While you\'re here candidates, 1 from steps the route passed (quests 888) · passed quests on the way on · flight step shown on', lines.join('\n'));
	assert.ok(!lines.some((l) => l.startsWith('Held line: ')), 'no held line without one');
});

test('the line the arrow holds says what its quest opens, and a switch turned off reads off', () => {
	const lines = report(`${CANDIDATES}
HELD = { quest = 844, step = 3 }
uistub.player.level = 20
HopHopQuest.Set("fork.passedWork", false)`);
	assert.ok(lines.includes('Held line: quest 844 opens 6620 XP over 7 quests at level 20'), lines.join('\n'));
	assert.ok(lines.find((l) => l.startsWith('On the way: ')).includes('passed quests on the way off'), lines.join('\n'));
});

test('the last line the arrow took says its quest, source, XP, time, the toast and how it ended, until the report is cleared', () => {
	const lines = report(`${CANDIDATES}
HopHopQuest.OnTheWay.Took({ quest = 888, step = 9, kind = "work", source = "passed", xp = 350, secs = 64 })
HopHopQuest.OnTheWay.Let("went back to the guide: you skipped the line")
LINES = HopHopQuest.UI.RoutingReport.Lines()
HopHopQuest.UI.RoutingReport.Clear()`);
	const last = lines.find((l) => l.startsWith('Last line taken: '));
	assert.ok(last && last.startsWith('Last line taken: quest 888 (passed), about 350 XP for 64 s \u00b7 toast shown \u00b7 let go '), lines.join('\n'));
	assert.ok(last.endsWith(': went back to the guide: you skipped the line'), last);
	assert.ok(!report.after.some((l) => l.startsWith('Last line taken: ')), 'Clear routing report forgets it');
	assert.ok(report.after.some((l) => l.startsWith('On the way: ')), 'the live lines stay');
});

test('a row the arrow rests says it rests, not that it was not weighed (the Stranglethorn report of 2026-12-05, quest 605)', () => {
	const rows = `E.GetWhileHereList = function() return { { quest = 605, step = 12, index = 1, here = "work", yards = 280 } } end
LINES = HopHopQuest.UI.RoutingReport.Lines()`;
	const rested = report(`${rows.replace('LINES', 'E.RowRests = function() return true end\nLINES')}`);
	const row = rested.find((l) => l.startsWith('  quest 605 (work)'));
	assert.ok(row && row.includes('it rests, and comes back on a later leg'), rested.join('\n'));
	const plain = report(`${rows.replace('LINES', 'E.RowRests = function() return false end\nLINES')}`);
	assert.ok(plain.find((l) => l.startsWith('  quest 605 (work)')).includes('its last poll did not weigh this line (a kind it does not take, a line of the step on screen, or past the nearest lines it weighs)'), plain.join('\n'));
});

// The Scarlet Monastery report of 2026-12-10: Autopilot on and a dungeon pick-up guide open, so the arrow weighed no line. A
// hand-in row read "did not weigh this line in its last poll (a kind it does not take)", and a hand-in is a kind it takes.
test('a row says the reason of a poll that weighed no line, not a kind it does not take', () => {
	const why = 'it takes no line by itself: the guide open is not a leveling guide, and with Autopilot on such a guide keeps its own way';
	const lines = report(`local base = E.RoutingState
E.RoutingState = function() local s = base() s.aim.weighed, s.aim.why = false, "${why}" return s end
E.GetWhileHereList = function() return { { quest = 1113, step = 3, index = 1, here = "turnin", yards = 180, way = "later", wayLeg = 1, waySecs = 16 } } end
E.RowRests = function() return false end
LINES = HopHopQuest.UI.RoutingReport.Lines()`);
	const row = lines.find((l) => l.startsWith('  quest 1113 (turnin)'));
	assert.ok(row && row.endsWith(`the arrow is not on it: ${why}`), lines.join('\n'));
	assert.ok(!lines.some((l) => /a kind it does not take\)$/.test(l)), lines.join('\n'));
});
