'use strict';
// Which creatures count for an objective line is answered by QuestDB.LineCreatures (kill lines: LineNpcs; item lines:
// ItemCreatures). The marks (nameplates, map pins) and Engine's here-planner read it; the lower-level pieces are read only
// where the answer is deliberately narrower (the Engine's work lines keep the droppers worth hunting, Own.itemSources).
// A new reader that calls a piece directly gets its own answer for the line, and this test names it.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { ROOT } = require('../tools/lib/paths');

function luaFiles(dir, out = []) {
	for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
		const p = path.join(dir, e.name);
		if (e.isDirectory()) luaFiles(p, out);
		else if (e.name.endsWith('.lua') && !/Guides\.lua$/.test(e.name)) out.push(p);
	}
	return out;
}

// piece -> files that may call it besides QuestDB.lua, each with its reason
const ALLOWED = {
	'ItemExtraNpcs': {
		'addon/HopHopQuest/Core/Engine.lua': 2, // Own.goalCreatures and Own.objectiveGoal: the work lines add the guide's creatures to the droppers worth hunting
	},
	'LineNpcs': {},
};

test('only QuestDB, and the named work-line readers, call the pieces of the creature list', () => {
	const found = {};
	for (const file of luaFiles(path.join(ROOT, 'addon', 'HopHopQuest'))) {
		const rel = path.relative(ROOT, file).replace(/\\/g, '/');
		if (rel.endsWith('Quests/QuestDB.lua')) continue;
		const lines = fs.readFileSync(file, 'utf8').split('\n');
		lines.forEach((line) => {
			if (/^\s*--/.test(line)) return;
			for (const piece of Object.keys(ALLOWED)) {
				if (new RegExp(`\\b(?:Q|QD|QuestDB)\\.${piece}\\(`).test(line)) {
					found[piece] = found[piece] || {};
					found[piece][rel] = (found[piece][rel] || 0) + 1;
				}
			}
		});
	}
	assert.deepEqual(found, { ItemExtraNpcs: ALLOWED.ItemExtraNpcs });
});

test('the quest marks and the Engine here-planner ask QuestDB.LineCreatures or ItemCreatures', () => {
	const tracker = fs.readFileSync(path.join(ROOT, 'addon/HopHopQuest/Quests/Tracker.lua'), 'utf8');
	assert.match(tracker, /Q\.LineCreatures\(/);
	assert.doesNotMatch(tracker, /Q\.(?:LineNpcs|ItemExtraNpcs|ObjectiveNpcs)\(/);
	const engine = fs.readFileSync(path.join(ROOT, 'addon/HopHopQuest/Core/Engine.lua'), 'utf8');
	assert.match(engine, /QD\.ItemCreatures\(/);
});
