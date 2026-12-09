// One camp rule ranks a goal's places: its yards plus the walk its camp adds over a typical camp for the kills still to
// do (Spots.campYards, Core/Engine.lua, from Course/CampModel.lua). The arrow ranked camps by yards alone, so it led to a
// camp of 2 Savannah Prowlers in the Barrens (615 s more for 12 kills) and a camp of 4 Thistlefur Avengers in
// Ashenvale (311 s more), where a camp of 5 to 7 lay a little farther. Every reader that ranks a goal's places for the
// player asks the rule: the arrow's pick (Spots.repick), the step's goal choice (Own.fieldDistance) and the step tour
// (Own.fieldPoint). A reader that ranks by Spots.edge alone picks other camps than the arrow and turns it back and forth.
// The planners that price the guide's own later work (Own.hereWork on route, Own.orderPoints, Own.liveFill) price it at
// the guide's camp (Own.guideWorkAt), not at the goal's point: a small camp nearby then reads as free.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const ENGINE = path.join(__dirname, '..', 'addon', 'HopHopQuest', 'Core', 'Engine.lua');
const MODEL = path.join(__dirname, '..', 'addon', 'HopHopQuest', 'Core', 'Course', 'CampModel.lua');

const src = fs.readFileSync(ENGINE, 'utf8');
function body(name) {
	const at = src.indexOf(`function ${name}(`);
	assert.ok(at >= 0, `${name} exists`);
	return src.slice(at, src.indexOf('\nend\n', at));
}

test('every reader that ranks a goal\'s places asks the camp rule', () => {
	for (const name of ['Spots.repick', 'Own.fieldDistance', 'Own.fieldPoint']) {
		const b = body(name);
		assert.match(b, /Spots\.campUnits\(goal\)/, `${name} counts the kills still to do`);
		assert.match(b, /Spots\.campYards\(goal, /, `${name} adds the camp's walk`);
	}
	// The worn-camp hop measures yards alone: its limit (Spots.RELEASE) is a walk, not a price.
	assert.match(body('Spots.repick'), /Spots\.hopsTo\(stale, bestD\)/);
});

test('the camp rule reads the shared camp model', () => {
	assert.match(body('Spots.campYards'), /CM\.extraYards\(n\)/);
	assert.match(body('Spots.campYards'), /Spots\.campSize\(goal, /);
});

test('the guide\'s own later work is priced at its camp', () => {
	assert.match(body('Own.hereWork'), /Own\.guideWorkAt\(goal, c\)/);
	assert.match(body('Own.orderPoints'), /Own\.guideWorkAt\(goal, c\)/);
	assert.match(body('Own.liveFill'), /Own\.guideWorkAt\(goal, c\)/);
	assert.match(body('Spots.guideCamp'), /Spots\.takes\(goal, s\)/);
});

test('mobs killed lately are back after one respawn time', () => {
	const model = fs.readFileSync(MODEL, 'utf8');
	assert.match(model, /CampModel\.respawn \/ low/);
});
