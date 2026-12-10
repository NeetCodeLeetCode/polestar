// One rule says which zones a walk leaves out of its danger table: Nav.danger.WalkTable (Nav/Danger.lua), through
// Danger.OwnZone. A walk's start or goal zone counts as its own only deep in it; with a safer zone within 150 yd it is
// priced like any other (a level 11 on Skywatcher Plateau, whose west strip the walking maps read as Desolace, was
// walked 2,249 yd through Desolace). A caller that builds the table from Danger.ZoneAt itself skips that rule, so no
// file but Danger.lua calls Danger.Table, and the two callers ask WalkTable.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const ADDON = path.join(__dirname, '..', 'addon');

function luaFiles(dir, out = []) {
	for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
		const p = path.join(dir, e.name);
		if (e.isDirectory()) luaFiles(p, out);
		else if (e.name.endsWith('.lua')) out.push(p);
	}
	return out;
}

test('only Nav/Danger.lua builds a danger table from zones; the walks and estimates ask WalkTable', () => {
	const direct = [];
	const askers = [];
	for (const file of luaFiles(ADDON)) {
		const rel = path.relative(ADDON, file).split(path.sep).join('/');
		const src = fs.readFileSync(file, 'utf8');
		for (const m of src.matchAll(/\b(?:D|Danger|danger)\.Table\s*\(/g)) {
			if (rel !== 'HopHopQuest/Nav/Danger.lua') direct.push(`${rel}:${src.slice(0, m.index).split('\n').length}`);
		}
		if (/\bD\.WalkTable\s*\(/.test(src)) askers.push(rel);
	}
	assert.deepEqual(direct, [], `danger tables built outside Nav/Danger.lua: ${direct.join(', ')}`);
	assert.deepEqual(askers.sort(), ['HopHopQuest/Nav/Travel.lua', 'HopHopQuest/Nav/Walk.lua']);
});

test('WalkTable takes each end through OwnZone', () => {
	const src = fs.readFileSync(path.join(ADDON, 'HopHopQuest/Nav/Danger.lua'), 'utf8');
	const body = src.match(/function Danger\.WalkTable\([^)]*\)([\s\S]*?)\nend\n/);
	assert.ok(body, 'Danger.WalkTable is defined');
	assert.match(body[1], /Danger\.Table\(level, Danger\.OwnZone\(level, map, sx, sy\), Danger\.OwnZone\(level, gmap, tx, ty\)\)/);
});
