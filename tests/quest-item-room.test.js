'use strict';
// The quest item cleanup window (UI/QuestItemRoom.lua, fork.questItemCleanup): a row per leftover quest item with
// its own Delete button, the button reading "Press again to delete" while its row is armed, nothing listed with the
// switch off. Against the real Core, Theme and UI and the fakes of tests/lua/stub_ui.lua; the list is faked here
// (tests/quest-leftovers.test.js covers where it comes from).

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

const FILES = ['Core/Core.xml', 'Theme/Theme.xml', 'Quests/Quests.xml', 'UI/UI.xml'];

function run(script) {
	return runAddon({
		stubs: ['stub_world.lua', 'stub_ui.lua'],
		addons: [{ name: 'HopHopQuest', files: FILES }],
		script: `uistub.install()
stub.login()
local Q = HopHopQuest.QuestDB
local bags = {
	{ bag = 0, slot = 1, id = 750, count = 3, name = "Murloc Eye", icon = 111 },
	{ bag = 1, slot = 2, id = 772, count = 1, name = "Bent Spear", icon = 222 },
}
armedNow = nil
pressed = {}
Q.LeftoverSlots = function() return bags end
Q.ArmedLeftover = function() return armedNow end
Q.PressLeftover = function(e)
	pressed[#pressed + 1] = e.name
	armedNow = { bag = e.bag, slot = e.slot, id = e.id, count = e.count }
	return "armed"
end
${script}`,
	}).emitted[0];
}

test('the window lists a row per leftover with its own Delete button; the armed row says to press again', () => {
	const out = run(`HopHopQuest.UI.ShowQuestItemRoom()
local rows = HopHopQuestQuestItemRoom.rows
local first = { rows[1].Title:GetText(), rows[2].Title:GetText(), rows[1].Delete.Label:GetText() }
rows[1].Delete:GetScript("OnClick")(rows[1].Delete)
emit({ first = first, count = HopHopQuest.UI.QuestItemCount(), pressed = pressed, armed = rows[1].Delete.Label:GetText(), other = rows[2].Delete.Label:GetText(), shown = rows[1]:IsShown() })`);
	assert.deepEqual(out.first, ['Murloc Eye x3', 'Bent Spear', 'Delete']);
	assert.equal(out.count, 2);
	assert.deepEqual(out.pressed, ['Murloc Eye'], 'one press reaches only its own row');
	assert.equal(out.armed, 'Press again to delete');
	assert.equal(out.other, 'Delete');
});

test('with the switch off the window does not open and nothing is counted', () => {
	const out = run(`HopHopQuest.Set("fork.questItemCleanup", false)
emit({ opened = HopHopQuest.UI.ShowQuestItemRoom(), count = HopHopQuest.UI.QuestItemCount(), frame = HopHopQuestQuestItemRoom ~= nil })`);
	assert.equal(out.opened, false);
	assert.equal(out.count, 0);
	assert.equal(out.frame, false);
});
