'use strict';
// The quest timeline (addon/HopHopQuest/Core/QuestTimeline.lua), its report block (UI/RoutingReportQuests.lua) and the
// report's no-cut mode (UI.Report.Details({ full = true })): every line carries a clock time, who made the move, and
// nothing is cut.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

function core(script) {
	return runAddon({
		stubs: ['stub_world.lua'],
		addons: [{ name: 'HopHopQuest', files: ['Core/Core.xml'] }],
		script: `stub.login()
local PL, QT = HopHopQuest.PlayerLog, HopHopQuest.QuestTimeline
${script}`,
	}).emitted;
}

test('an accept says who took the quest; a hand accept carries the guide\'s verdict', () => {
	const [out] = core(`
		HopHopQuest.RoutePlan.Planned = function() return false end -- a route that plans none of them: the verdict is "off the guide"
		PL.Auto(7001)
		stub.fire("QUEST_ACCEPTED", 1, 7001)
		stub.fire("QUEST_ACCEPTED", 2, 5386)
		stub.fire("QUEST_TURNED_IN", 7003, 450, 12)
		PL.Auto(7002)
		stub.fire("QUEST_TURNED_IN", 7002, 300, 0)
		stub.fire("QUEST_REMOVED", 7002)
		stub.fire("QUEST_REMOVED", 9000)
		local list, c = QT.Entries(), QT.Counts()
		local rows = {}
		for i, e in ipairs(list) do rows[i] = e.kind .. "|" .. e.text .. "|" .. tostring(e.class) .. "|" .. tostring(e.wall ~= nil) end
		emit({ rows = rows, c = c })`);
	assert.match(out.rows[0], /^accepted\|quest 7001 accepted by auto-accept\|nil\|true$/);
	assert.match(out.rows[1], /^accepted\|quest 5386 accepted by hand, or started by an item or the game · off the guide\|off\|true$/);
	assert.match(out.rows[2], /^turnin\|quest 7003 handed in by hand · 450 XP/);
	assert.match(out.rows[3], /^turnin\|quest 7002 handed in by auto turn-in · 300 XP/);
	assert.match(out.rows[4], /^left\|quest 9000 left the log with no hand-in/);
	assert.equal(out.rows.length, 5, 'a hand-in\'s own QUEST_REMOVED is no abandon');
	assert.equal(out.c.accepted, 2);
	assert.equal(out.c.byHand, 3);
});

test('objective progress and a quest becoming ready are one timed line each', () => {
	const [out] = core(`
		local have, ready = 2, false
		HopHopQuest.Compat.GetLogQuests = function() return { 783 } end
		HopHopQuest.Compat.IsQuestReadyForTurnIn = function() return ready end
		HopHopQuest.Compat.GetQuestObjectives = function() return { { text = "Raptor slain: " .. have .. "/3", type = "monster", numFulfilled = have, numRequired = 3 } } end
		QT.Diff() -- the first look only sets the baseline
		have = 3
		QT.Diff()
		ready = true
		QT.Diff()
		QT.Diff() -- nothing changed: nothing written
		local rows = {}
		for i, e in ipairs(QT.Entries()) do rows[i] = e.kind .. "|" .. e.text end
		emit({ rows = rows })`);
	assert.deepEqual(out.rows, [
		'progress|quest 783 · kill 3/3 · Raptor slain: 3/3',
		'ready|quest 783 · every objective done, ready to hand in',
	]);
});

test('the report lists the timeline with clock times, and nothing in it is cut', () => {
	const [out] = runAddon({
		stubs: ['stub_ui.lua'],
		addons: [{ name: 'HopHopQuest', files: ['Core/Core.xml', 'Theme/Theme.xml', 'UI/UI.xml'] }],
		script: `uistub.install()
stub.login()
local QT = HopHopQuest.QuestTimeline
local RR = HopHopQuest.UI.RoutingReport
-- The first line of the quests block, the second block of the report.
local function quests(lines) for i, l in ipairs(lines) do if l == "[begin quests]" then return lines[i + 1] end end end
local before = quests(RR.Lines())
QT.Note(5386, "accepted", "quest 5386 accepted by hand, or started by an item or the game · off the guide", "off", true)
QT.Note(783, "progress", "quest 783 · kill 3/3 · Raptor slain: 3/3")
local long = string.rep("x", 300)
for i = 1, 30 do HopHopQuest.Log(i .. " " .. long) end
local lines = RR.Lines()
local logHead, logN, longest = nil, 0, 0
for i, line in ipairs(lines) do
	if line:find("^Log:") then logHead = line end
	if line:find("^> ") then logN = logN + 1 end
	if #line > longest then longest = #line end
end
emit({ before = before, lines = lines, logHead = logHead, logN = logN, longest = longest })`,
	}).emitted;
	assert.match(out.before, /^Quest timeline: nothing since/);
	const text = out.lines.join('\n');
	assert.match(text, /Quest timeline: 2 lines · 1 accepted \(1 by hand\) · 1 progress · 0 ready · 0 hand-ins · 0 left the log/);
	assert.match(text, /\d\d:\d\d:\d\d \(just now\) · accepted · quest 5386 accepted by hand/);
	assert.match(out.logHead, /^Log: the last \d+ debug lines, oldest first, each with its clock time$/);
	assert.ok(out.logN >= 30, `the log tail is more than 5 lines (${out.logN})`);
	assert.ok(out.longest >= 300, `a long log line is kept whole (${out.longest})`);
});
