'use strict';
// A plain `collect` of an item that a `use` goal of the next step spends for a quest (the Mulgore
// guide: Tender Strider Meat at the well, given to the village's runner for Kyle's Gone Missing).
// A character who already handed that quest in no longer needs the item: the collect goes done
// with its use, as it does when both lie in one step (Own.usedLaterDone). Each guide is compiled
// from the fixture data and played against the stub world (tests/helpers/play-guide.js).

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { playGuide, statuses } = require('./helpers/play-guide');

const GUIDE = [
	'step Take',
	'  accept 654 "Field Sampling"',
	'step Gather',
	'  collect 9439 "Sample"',
	'step Spend',
	'  use 9439 "Sample" quest 654.2',
	'step Then',
	'  task "Go on"',
];

test('a collect whose item the next step uses for a quest handed in is done with it', () => {
	const [taken, handedIn] = playGuide(
		GUIDE,
		`w.accept(654, { { type = "item", text = "Sample", need = 1 } }, "Field Sampling")
		snap()
		w.turnIn(654)
		snap()`,
	);
	assert.notEqual(statuses(taken, 2)[0], 'done', 'a character on the quest still gathers it');
	assert.equal(taken.live, 2);
	assert.equal(statuses(handedIn, 2)[0], 'done', 'the quest the item was for is handed in');
	assert.equal(handedIn.live, 4, 'the route no longer holds the gather');
});

test('a quest taken but not done leaves the gather open', () => {
	const [taken] = playGuide(
		GUIDE,
		`w.accept(654, { { type = "item", text = "Sample", need = 1 } }, "Field Sampling")
		snap()`,
	);
	assert.notEqual(statuses(taken, 2)[0], 'done');
	assert.equal(taken.live, 2);
});

test('the gather ends with the first use of its item: a later use for another quest does not close it', () => {
	const [, handedIn] = playGuide(
		['step Take', '  accept 654 "Field Sampling"', 'step Gather', '  collect 9439 "Sample"', 'step Spend', '  task "Go on"', 'step Far', '  use 9439 "Sample" quest 654.2', 'step Then', '  task "Go on"'],
		`w.accept(654, { { type = "item", text = "Sample", need = 1 } }, "Field Sampling")
		snap()
		w.turnIn(654)
		snap()`,
	);
	assert.notEqual(statuses(handedIn, 2)[0], 'done', 'a use two steps on is not the item\'s next use');
});
