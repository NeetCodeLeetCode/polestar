// One rule says which spawn spots of a goal a pick may take: Spots.takes (Core/Engine.lua). It leaves out the
// alternatives: the other places a target spawns, and the camps a camp pick of our own guide leaves out
// (Core/CampOrder.lua). A planner that tests `alt` itself drifts from the camp picks: On the way lines measured to
// alternatives the arrow never takes on its own, and the step reorder priced walks to them. One rule, Spots.hopsTo,
// says how far a camp left on its own may hop: the camp release and the worn camp both ask it.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const ADDON = path.join(__dirname, '..', 'addon');
const ENGINE = path.join(ADDON, 'Polestar', 'Core', 'Engine.lua');

function luaFiles(dir, out = []) {
	for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
		const p = path.join(dir, e.name);
		if (e.isDirectory()) luaFiles(p, out);
		else if (e.name.endsWith('.lua')) out.push(p);
	}
	return out;
}

// Files that read a spot's `alt` for another reason: the guide loader parses and checks it, the map draws an
// alternative dimmer. Other `.alt` fields (a dungeon tally, a tooltip count, a button spec) are no spot's.
const OTHER = new Set([
	'Polestar/Core/Guides.lua',
	'Polestar/Nav/Layers.lua',
	'Polestar/Dungeons/XP.lua',
	'Polestar/UI/LevelTip.lua',
	'Polestar/Theme/Widgets.lua',
]);

test('only Spots.takes reads whether a spot is an alternative', () => {
	const reads = [];
	for (const file of luaFiles(ADDON)) {
		const rel = path.relative(ADDON, file).split(path.sep).join('/');
		if (rel.startsWith('Polestar_Guides') || OTHER.has(rel)) continue;
		fs.readFileSync(file, 'utf8').split('\n').forEach((text, i) => {
			if (!/\.alt\b/.test(text) || /^\s*--/.test(text)) return;
			if (/^\tif s\.alt and not manual then return false end$/.test(text)) return; // the rule itself
			reads.push(`${rel}:${i + 1}: ${text.trim()}`);
		});
	}
	assert.deepEqual(reads, [], `readers of a spot's alt besides Spots.takes:\n${reads.join('\n')}`);
});

test('every planner that picks or prices a camp asks Spots.takes', () => {
	const src = fs.readFileSync(ENGINE, 'utf8');
	const body = (name) => {
		const at = src.indexOf(`function ${name}(`);
		assert.ok(at >= 0, `${name} exists`);
		const end = src.indexOf('\nend\n', at);
		return src.slice(at, end);
	};
	for (const name of ['Spots.cap', 'Spots.repick', 'Own.fieldDistance', 'Own.fieldPoint', 'Own.hereLevelOk', 'Own.hereDistance', 'Own.hereGoalEdge', 'Engine.SpotIndexOf']) {
		assert.match(body(name), /Spots\.takes\(/, `${name} asks Spots.takes`);
	}
	const free = fs.readFileSync(path.join(ADDON, 'Polestar_FreeMode', 'Free.lua'), 'utf8');
	assert.match(free, /SpotTakes\(g, s\)/, "Free mode's places ask the rule");
});

test('the camp release and the worn camp hop through one limit, Spots.hopsTo', () => {
	const src = fs.readFileSync(ENGINE, 'utf8');
	assert.match(src, /moveOn == "dry" and not Spots\.hopsTo\(stale, bestKey\)/);
	assert.match(src, /curWorn and \(spread or stale or nearer or Spots\.hopsTo\(stale, bestKey\)\)/);
	// No other reader compares a distance with the hop limit itself.
	const bare = src.split('\n').filter((l) => /Spots\.RELEASE\b/.test(l) && !/^\s*--/.test(l) && !/key <= Spots\.RELEASE/.test(l));
	assert.deepEqual(bare, [], `Spots.RELEASE read outside Spots.hopsTo:\n${bare.join('\n')}`);
});
