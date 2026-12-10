// One rule says the highest level that gives no experience (grey) at a player level: ns.GreyLevel
// (Core/Init.lua). Quests (Q.GreyLevel), mobs (Levels) and rares (Rares.GreyLevel) read it. A fourth copy of
// the formula drifts from the others, so only Init.lua names it.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { runAddon } = require('./helpers/lua');

const ADDON = path.join(__dirname, '..', 'addon');
const FORMULA = /floor\(\s*\w+\s*\/\s*10\s*\)\s*-\s*5|-\s*5\s*-\s*(math\.)?floor\(\s*\w+\s*\/\s*10\s*\)/;

function luaFiles(dir, out = []) {
	for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
		const p = path.join(dir, e.name);
		if (e.isDirectory()) luaFiles(p, out);
		else if (e.name.endsWith('.lua') && !/Guides\.lua$/.test(e.name)) out.push(p);
	}
	return out;
}

test('only ns.GreyLevel holds the grey level formula', () => {
	const copies = [];
	for (const file of luaFiles(ADDON)) {
		fs.readFileSync(file, 'utf8').split('\n').forEach((text, i) => {
			if (/^\s*--/.test(text) || !FORMULA.test(text)) return;
			copies.push(`${path.relative(ADDON, file)}:${i + 1}: ${text.trim()}`);
		});
	}
	assert.equal(copies.length, 1, `the formula lives in Core/Init.lua only:\n${copies.join('\n')}`);
	assert.match(copies[0], /^HopHopQuest\/Core\/Init\.lua/);
});

test('the quest, mob and rare readers return the same grey level for every player level', () => {
	const [rows] = runAddon({
		stubs: ['stub_world.lua'],
		addons: ['HopHopQuest'],
		login: true,
		script: `local out = {}
for l = 1, 60 do
	out[#out + 1] = { l, HopHopQuest.GreyLevel(l), HopHopQuest.QuestDB.GreyLevel(l), HopHopQuest.Rares.GreyLevel(l) }
end
emit(out)`,
	}).emitted;
	assert.equal(rows.length, 60);
	for (const [l, compat, quest, rare] of rows) {
		assert.equal(quest, compat, `quest grey level at ${l}`);
		assert.equal(rare, compat, `rare grey level at ${l}`);
	}
	// A few known values of the Classic formula.
	const at = (l) => rows[l - 1][1];
	assert.deepEqual([at(5), at(10), at(20), at(39), at(40), at(60)], [0, 4, 13, 31, 31, 51]);
});
