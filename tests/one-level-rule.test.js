// One rule says how many levels over the player a line's mobs may be: Own.hereReach (Core/Engine.lua). It lifts the
// limit for work the player began (a kill counted), so the list does not drop the camp the player fights at (a level 34
// druid killed Lashtail Raptors, level 35 to 36, and no line named the quest). A reader that compares a line's mob
// levels with Own.hereTop itself drifts from it, so only the rule and the one build that sets the limit name it.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const ADDON = path.join(__dirname, '..', 'addon');

function luaFiles(dir, out = []) {
	for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
		const p = path.join(dir, e.name);
		if (e.isDirectory()) luaFiles(p, out);
		else if (e.name.endsWith('.lua') && !/Guides\.lua$/.test(e.name)) out.push(p);
	}
	return out;
}

test('only Own.hereReach reads the line level limit Own.hereTop', () => {
	const reads = [];
	for (const file of luaFiles(ADDON)) {
		const lines = fs.readFileSync(file, 'utf8').split('\n');
		lines.forEach((text, i) => {
			if (!/Own\.hereTop\b/.test(text) || /^\s*--/.test(text)) return;
			// the one build that sets it, and the rule that reads it
			if (/Own\.hereTop\s*=\s*\(player\.level/.test(text) || /return Own\.hereTop or math\.huge/.test(text)) return;
			reads.push(`${path.relative(ADDON, file)}:${i + 1}: ${text.trim()}`);
		});
	}
	assert.deepEqual(reads, [], `readers of the level limit besides Own.hereReach:\n${reads.join('\n')}`);
});

test('the candidate and its nearest camp both ask Own.hereReach with the line\'s started flag', () => {
	const src = fs.readFileSync(path.join(ADDON, 'HopHopQuest', 'Core', 'Engine.lua'), 'utf8');
	assert.match(src, /Own\.hereLevelOk\(goal, Own\.hereReach\(started\)\)/, 'hereFits reads the one rule');
	assert.match(src, /Own\.hereReach\(e\.started\)/, 'hereDistance reads the one rule');
});
