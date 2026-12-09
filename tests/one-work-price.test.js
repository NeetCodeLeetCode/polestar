// One price says how long a goal's work takes: Own.workSecs (Core/Engine.lua). It asks the shared camp model
// (Core/Course/CampModel.lua) through Spots.campSize, so a kill in a small camp costs its walk for every planner: the
// arrow that takes lines (Own.hereWork), the step reorder (Own.orderPoints and its window) and Still to do's trip
// verdict (Own.tripWorth). A planner that calls Score.Work itself prices every camp the same and drifts from the rest:
// the arrow took 12 Raptor Heads near the Crossroads (2 spawns) as 3 minutes of side work, where the sims say 20.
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

test('only Own.workSecs calls Score.Work', () => {
	const calls = [];
	for (const file of luaFiles(ADDON)) {
		const rel = path.relative(ADDON, file).split(path.sep).join('/');
		if (rel.startsWith('HopHopQuest_Guides') || rel === 'HopHopQuest/Core/Course/Score.lua') continue;
		fs.readFileSync(file, 'utf8').split('\n').forEach((text, i) => {
			if (!/Score\.Work\s*\(/.test(text) || /^\s*--/.test(text)) return;
			if (/^\treturn ns\.Course\.Score\.Work\(kills, ends, extra\), extra$/.test(text)) return; // the price itself
			calls.push(`${rel}:${i + 1}: ${text.trim()}`);
		});
	}
	assert.deepEqual(calls, [], `callers of Score.Work besides Own.workSecs:\n${calls.join('\n')}`);
});

test('the work price asks the camp model for the camp at the work place', () => {
	const src = fs.readFileSync(ENGINE, 'utf8');
	const body = (name) => {
		const at = src.indexOf(`function ${name}(`);
		assert.ok(at >= 0, `${name} exists`);
		return src.slice(at, src.indexOf('\nend\n', at));
	};
	assert.match(body('Own.workSecs'), /CampModel\.extraYards\(Spots\.campSize\(goal, c, x, y\)\)|CM\.extraYards\(Spots\.campSize\(goal, c, x, y\)\)/);
	// Every alternative camp's mobs are real: the camp size counts every place the target spawns.
	assert.match(body('Spots.campSize'), /Spots\.takes\(goal, s, nil, true\)/);
	for (const name of ['Own.hereWork', 'Own.orderPoints', 'Own.tripWorth']) assert.match(body(name), /Own\.workSecs\(/, `${name} prices with Own.workSecs`);
});
