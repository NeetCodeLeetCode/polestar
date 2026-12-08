'use strict';
// The routing report's "Build stamp" and "Finished quests" lines (addon/HopHopQuest/UI/RoutingReportBuild.lua, fork):
// the build the report came from (the TOC field X-Build) and the quests the character has finished, as ids and
// ranges. Against the real Core, Theme and UI and the fakes of tests/lua/stub_ui.lua. The reader of
// tools/lib/routing-report.js must read the lines back.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');
const { parseReport } = require('../tools/lib/routing-report');
const { scoreReport } = require('../tools/lib/report-score');

const FILES = ['Core/Core.xml', 'Theme/Theme.xml', 'UI/UI.xml'];

function report(setup) {
	return runAddon({
		stubs: ['stub_ui.lua'],
		addons: [{ name: 'HopHopQuest', files: FILES }],
		script: `uistub.install()
stub.login()
${setup}
emit({ lines = HopHopQuest.UI.RoutingReport.Lines() })`,
	}).emitted[0].lines;
}

test('the report names the build stamp and lists the finished quests as ranges', () => {
	const lines = report(`stub.addonMeta.HopHopQuest = { ["X-Build"] = "0628446bf" }
C_QuestLog = C_QuestLog or {}
C_QuestLog.GetAllCompletedQuestIDs = function() return { 12, 1, 2, 3, 3, 9, 13, 14, 40 } end`);
	const i = lines.indexOf('Finished quests: 8 · ids and ranges');
	assert.ok(i >= 0, lines.join('\n'));
	assert.equal(lines[i + 1], '  1-3, 9, 12-14, 40');
	assert.ok(lines.includes('Build stamp: 0628446bf'), lines.join('\n'));
});

test('a long list wraps at 90 characters', () => {
	const lines = report(`C_QuestLog = C_QuestLog or {}
C_QuestLog.GetAllCompletedQuestIDs = function()
	local t = {}
	for i = 1, 400 do t[#t + 1] = i * 3 end
	return t
end`);
	const i = lines.findIndex((l) => l.startsWith('Finished quests: 400'));
	assert.ok(i >= 0, lines.join('\n'));
	const rows = [];
	for (let j = i + 1; /^ {2}\d/.test(lines[j]); j++) rows.push(lines[j]);
	assert.ok(rows.length > 3);
	assert.ok(rows.every((r) => r.length <= 92), rows.join('\n'));
	assert.equal(rows.join(' ').replace(/,/g, '').split(/\s+/).filter(Boolean).length, 400);
});

test('a client without the call says so, and a missing stamp reads unknown', () => {
	const lines = report(`C_QuestLog = C_QuestLog or {}
C_QuestLog.GetAllCompletedQuestIDs = nil
stub.addonMeta.HopHopQuest = nil`);
	assert.ok(lines.includes('Finished quests: not available from the game'), lines.join('\n'));
	assert.ok(lines.some((l) => /^Build stamp: \S+$/.test(l)), lines.join('\n'));
});

test('the reader and the scorecard use the stamp and the list', () => {
	const text = `HopHopQuest routing report
Build stamp: 0628446bf
Finished quests: 9 · ids and ranges
  1-3, 9, 12-14, 40
HopHopQuest 0.4.3.1 Beta · client 1.60.1 (71139) · enUS`;
	const r = parseReport(text);
	assert.equal(r.build.stamp, '0628446bf');
	assert.deepEqual(r.finishedQuests.ids, [1, 2, 3, 9, 12, 13, 14, 40]);
	assert.equal(r.finishedQuests.count, 9);
	const { card } = scoreReport(text);
	assert.equal(card.build, '0628446bf');
	assert.ok(!card.missing.some((m) => m.field === 'build hash' || m.field === 'finished quests'));
	assert.equal(scoreReport(text, { build: 'abc1234' }).card.build, 'abc1234');
});
