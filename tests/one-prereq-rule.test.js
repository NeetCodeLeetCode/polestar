// One rule says whether a quest's prerequisites are handed in: Lookup.PrereqsDone (Lookup/Sources.lua). A second copy
// drifts (a new field on one side), so no other file in the addon defines a function of that job.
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

test('only Lookup.PrereqsDone reads a Codex quest\'s pre and preAny lists to say they are done', () => {
	const copies = [];
	for (const file of luaFiles(ADDON)) {
		const src = fs.readFileSync(file, 'utf8');
		// the rule's shape: every `pre` quest must be completed (return false on the first not), then one of `preAny`
		const all = /ipairs\(\s*\w+\.pre\s+or\s+\{\}\s*\)\s*do\s*\n\s*if\s+not\s+\w+\.IsQuestCompleted\(\w+\)\s+then\s+return\s+false\s+end/g;
		for (const m of src.matchAll(all)) {
			const line = src.slice(0, m.index).split('\n').length;
			copies.push(`${path.relative(ADDON, file)}:${line}`);
		}
	}
	assert.equal(copies.length, 1, `second copies of the prerequisite rule: ${copies.join(', ')}`);
	assert.match(copies[0], /^HopHopQuest\/Lookup\/Sources\.lua:/);
});
