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

// Own.usedQuestDone (the item a quest becomes, QuestDB.UsesOnly) reads the next step the same way. The quest
// database is stubbed: it says quest 654 uses item 9439 without asking for it.
const STUB = `HopHopQuest.QuestDB = {
		IsLoaded = function() return true end,
		UsesOnly = function(q, i) return q == 654 and i == 9439 end,
		Asks = function() return false end,
		HandsOver = function(q, i) return q == 654 and i == 9439 end,
	}`;
const QUEST = ['step Take', '  accept 654 "Field Sampling"', 'step Gather', '  collect 9439 "Sample"', 'step Work', '  turnin 654 "Field Sampling"', 'step Then', '  task "Go on"'];

test('a collect of an item the next step\'s quest is made from is done once that quest is handed in', () => {
	const [taken, handedIn] = playGuide(
		QUEST,
		`${STUB}
		w.accept(654, { { type = "item", text = "Sample", need = 1 } }, "Field Sampling")
		snap()
		w.turnIn(654)
		snap()`,
	);
	assert.notEqual(statuses(taken, 2)[0], 'done', 'a character on the quest still gathers it');
	assert.equal(statuses(handedIn, 2)[0], 'done');
	assert.equal(handedIn.live, 4);
});
