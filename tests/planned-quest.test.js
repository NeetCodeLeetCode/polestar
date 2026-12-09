'use strict';
// "Does the route plan quest q" has one answer, RoutePlan.Planned. The player log, the accept refusal and Autopilot's off-guide rule
// ask it; nothing else reads the plan's "unplanned" word or the loaded guide's names to decide it. A new reader that does gets its
// own answer, so this test names the only files that may.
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

function filesWith(re) {
	const hits = [];
	for (const file of luaFiles(path.join(ROOT, 'addon', 'HopHopQuest'))) {
		const rel = path.relative(ROOT, file).replace(/\\/g, '/').replace('addon/HopHopQuest/', '');
		const has = fs.readFileSync(file, 'utf8').split('\n').some((l) => !/^\s*--/.test(l) && re.test(l));
		if (has) hits.push(rel);
	}
	return hits.sort();
}

test('only RoutePlan reads the plan\'s "unplanned" word, and one display line', () => {
	assert.deepEqual(filesWith(/"unplanned"/), ['Core/RoutePlan.lua', 'UI/QuestieTurnIns.lua']);
});

test('only RoutePlan asks the loaded guide for the quests it names (Engine.GuideNames)', () => {
	const callers = filesWith(/(?<!function\s)\bE(?:ngine)?\.GuideNames\(/);
	assert.deepEqual(callers, ['Core/RoutePlan.lua']);
});

test('the player log asks RoutePlan.Planned for "off the guide"', () => {
	const src = fs.readFileSync(path.join(ROOT, 'addon/HopHopQuest/Core/PlayerLog.lua'), 'utf8');
	assert.match(src, /P\.Planned\(q\)/);
});
