// One rule says which spawn spots of a goal count: Spots.takes (Core/Engine.lua), for two questions. Where to send the
// player leaves out the alternatives: the other places a target spawns, and the camps a camp pick of our own guide leaves
// out (Core/CampOrder.lua). Where the work can be done counts every place it spawns: an alternative camp on the path is
// free kills in passing. A planner that tests `alt` itself drifts from the camp picks. One rule, Spots.hopsTo,
// says how far a camp left on its own may hop: the camp release and the worn camp both ask it.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const ADDON = path.join(__dirname, '..', 'addon');
const ENGINE = path.join(ADDON, 'HopHopQuest', 'Core', 'Engine.lua');

function luaFiles(dir, out = []) {
	for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
		const p = path.join(dir, e.name);
		if (e.isDirectory()) luaFiles(p, out);
		else if (e.name.endsWith('.lua')) out.push(p);
	}
	return out;
}

// Files that read a spot's `alt` for another reason: the guide loader parses and checks it, the camp pick sets it on
// the goal's own copy of its spots, the map draws an alternative dimmer. Other `.alt` fields (a dungeon tally, a
// tooltip count, a button spec) are no spot's.
const OTHER = new Set([
	'HopHopQuest/Core/Guides.lua',
	'HopHopQuest/Core/CampOrder.lua',
	'HopHopQuest/Nav/Layers.lua',
	'HopHopQuest/Dungeons/XP.lua',
	'HopHopQuest/UI/LevelTip.lua',
	'HopHopQuest/Theme/Widgets.lua',
]);

test('only Spots.takes reads whether a spot is an alternative', () => {
	const reads = [];
	for (const file of luaFiles(ADDON)) {
		const rel = path.relative(ADDON, file).split(path.sep).join('/');
		if (rel.startsWith('HopHopQuest_Guides') || OTHER.has(rel)) continue;
		fs.readFileSync(file, 'utf8').split('\n').forEach((text, i) => {
			if (!/\.alt\b/.test(text) || /^\s*--/.test(text)) return;
			if (/^\tif s\.alt and not ground then return false end$/.test(text)) return; // the rule itself
			reads.push(`${rel}:${i + 1}: ${text.trim()}`);
		});
	}
	assert.deepEqual(reads, [], `readers of a spot's alt besides Spots.takes:\n${reads.join('\n')}`);
});

test('every planner that picks or measures a camp asks Spots.takes, with the question it asks', () => {
	const src = fs.readFileSync(ENGINE, 'utf8');
	const body = (name) => {
		const at = src.indexOf(`function ${name}(`);
		assert.ok(at >= 0, `${name} exists`);
		return src.slice(at, src.indexOf('\nend\n', at));
	};
	const calls = (name) => body(name).match(/Spots\.takes\([^)]*\)/g) || [];
	// Where to send the player: no alternatives (no fourth argument, or the hand pick's own flag in Spots.repick).
	for (const name of ['Spots.cap', 'Own.fieldDistance', 'Own.fieldPoint']) {
		const c = calls(name);
		assert.ok(c.length > 0, `${name} asks Spots.takes`);
		for (const x of c) assert.doesNotMatch(x, /, true\)$/, `${name} sends the player only to the camps a pick takes: ${x}`);
	}
	assert.match(body('Spots.repick'), /Spots\.takes\(goal, s, cap, manual\)/, 'the arrow takes an alternative only by hand');
	// Where the work can be done: every place the target spawns.
	for (const name of ['Own.hereLevelOk', 'Own.hereDistance', 'Own.hereGoalEdge', 'Engine.SpotIndexOf']) {
		const c = calls(name);
		assert.ok(c.length > 0, `${name} asks Spots.takes`);
		for (const x of c) assert.match(x, /, true\)$/, `${name} measures the work's ground, alternatives too: ${x}`);
	}
	const free = fs.readFileSync(path.join(ADDON, 'HopHopQuest_FreeMode', 'Free.lua'), 'utf8');
	assert.match(free, /SpotTakes\(g, s\)/, "Free mode's places ask the rule");
});

test('the camp release and the worn camp hop through one limit, Spots.hopsTo', () => {
	const src = fs.readFileSync(ENGINE, 'utf8');
	assert.match(src, /moveOn == "dry" and not Spots\.hopsTo\(stale, bestD\)/);
	assert.match(src, /curWorn and \(spread or stale or nearer or Spots\.hopsTo\(stale, bestD\)\)/);
	// A first pick walks past ground worked lately only as far as that limit (the Gorilla Fang report, zip 43).
	assert.match(src, /ground and not moveOn and not Spots\.hopsTo\(stale, bestD\) and Spots\.hopsTo\(false, groundD\)/);
	// No other reader compares a distance with the hop limit itself.
	const bare = src.split('\n').filter((l) => /Spots\.RELEASE\b/.test(l) && !/^\s*--/.test(l) && !/key <= Spots\.RELEASE/.test(l));
	assert.deepEqual(bare, [], `Spots.RELEASE read outside Spots.hopsTo:\n${bare.join('\n')}`);
});
