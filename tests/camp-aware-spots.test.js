// One camp rule ranks a goal's places: its yards plus the walk its camp adds over a typical camp for the kills still to
// do (Spots.campYards, Core/Engine.lua, from Course/CampModel.lua). The arrow ranked camps by yards alone, so it led to a
// camp of 2 Savannah Prowlers in the Barrens (615 s more for 12 kills) and a camp of 4 Thistlefur Avengers in
// Ashenvale (311 s more), where a camp of 5 to 7 lay a little farther. Every reader that ranks a goal's places for the
// player asks the rule: the arrow's pick (Spots.repick), the step's goal choice (Own.fieldDistance) and the step tour
// (Own.fieldPoint). A reader that ranks by Spots.edge alone picks other camps than the arrow and turns it back and forth.
// A camp the walk to the pick passes comes first (Spots.firstOf), a spot picked by hand gets no camp weight
// (Spots.byHand), and the switch fork.campPick turns the weight off in one place (Spots.campUnits).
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

test('a camp on the way comes first, a hand pick holds, one switch', () => {
	assert.match(body('Spots.firstOf'), /Spots\.SWITCH/);
	assert.match(body('Spots.repick'), /Spots\.firstOf\(goal, near, nearD, new, /);
	assert.match(body('Own.fieldPoint'), /Spots\.firstOf\(goal, near, nearD, best, bestE\)/);
	assert.match(body('Own.fieldDistance'), /Spots\.firstOf\(goal, r\.n, r\.nd, r\.s, r\.d\)/);
	assert.match(body('Spots.repick'), /Spots\.byHand\[goal\] == cur\)\) and 0 or Spots\.campUnits\(goal\)/);
	assert.match(body('Spots.campUnits'), /ns\.Fork\.On\("campPick"\)/);
	// The step reorder's walk-away check measures to the camp the arrow leads to (Own.leadEdge).
	assert.match(body('Own.orderReach'), /Own\.leadEdge\(/);
	assert.doesNotMatch(body('Own.orderReach'), /Own\.hereGoalEdge\(/);
	// The routing report's notes of each camp taken over the nearest one (Course/CampLog.lua).
	assert.match(body('Spots.repick'), /Spots\.notePick\(goal, CL, /);
});

test('mobs killed lately are back after one respawn time', () => {
	const model = fs.readFileSync(MODEL, 'utf8');
	assert.match(model, /CampModel\.respawn \/ low/);
});
