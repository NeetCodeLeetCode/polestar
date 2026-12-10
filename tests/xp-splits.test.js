'use strict';

// /hophopquest xp lists the newest five saved levels and says how many more are
// saved; /hophopquest xp all lists every one and their sum (addon/HopHopQuest/QoL/XP.lua).

const test = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

function run(splits, arg) {
	const [said] = runAddon({
		stubs: ['stub_qol.lua'],
		before: 'stub.qol.level = 12',
		addons: [{ name: 'HopHopQuest', files: ['Core/Init.lua', 'Core/Compat.lua', 'Theme/Theme.xml', 'QoL/QoL.xml'] }],
		login: true,
		script: String.raw`
local s = HopHopQuest.QoL.State().xp
s.splits = {}
for _, sp in ipairs(${splits}) do s.splits[sp[1]] = { seconds = sp[2], kills = sp[3], quests = sp[4], partial = sp[5] } end
stub.messages = {}
HopHopQuest.RunCommand(${JSON.stringify(arg)})
local out = {}
for _, m in ipairs(stub.messages) do
	m = m:gsub("|c%x%x%x%x%x%x%x%x", ""):gsub("|r", "")
	if m:find("Level %d+:") or m:find("level") or m:find("levels") then out[#out + 1] = m:gsub("^.-: ", "", 1) end
end
emit(out)`,
	}).emitted;
	return said;
}

// Levels 2..11 saved, level 2 partial (the tracker started mid-level).
const TEN = `{ { 2, 600, 5, 1, true }, { 3, 1200, 10, 2 }, { 4, 1800, 15, 3 }, { 5, 2400, 20, 4 }, { 6, 3000, 25, 5 },
	{ 7, 3600, 30, 6 }, { 8, 4200, 35, 7 }, { 9, 4800, 40, 8 }, { 10, 5400, 45, 9 }, { 11, 6000, 50, 10 } }`;

test('/hophopquest xp: the newest five levels, then how many more are saved', () => {
	const said = run(TEN, 'xp');
	assert.deepEqual(said.filter((l) => l.startsWith('Level ')).map((l) => l.split(':')[0]),
		['Level 11', 'Level 10', 'Level 9', 'Level 8', 'Level 7']);
	assert.equal(said.at(-1), '5 earlier levels saved: /hophopquest xp all');
});

test('/hophopquest xp all: every saved level, the partial one marked, and their sum', () => {
	const said = run(TEN, 'xp all');
	const levels = said.filter((l) => l.startsWith('Level '));
	assert.equal(levels.length, 10);
	assert.equal(levels.at(-1), 'Level 2: 10m, 5 kills, 1 quest (partial)');
	assert.equal(said.at(-1), '10 levels: 9h 10m, 275 kills, 55 quests');
});

test('/hophopquest xp all with nothing saved says when a level is saved', () => {
	const said = run('{}', 'xp all');
	assert.deepEqual(said, ['No finished level saved yet: each level is saved when you reach the next.']);
});

test('/hophopquest xp with five or fewer saved adds no hint', () => {
	const said = run('{ { 11, 60, 1, 0 } }', 'xp');
	assert.deepEqual(said, ['Level 11: 1m, 1 kill, 0 quests']);
});
