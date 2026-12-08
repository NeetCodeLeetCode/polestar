'use strict';
// The routing report says why an objective line lost (UI/RoutingReport.lua, RR.WhyObjective). A pick-up has a budget of
// its own (Plan.allow, the hand-in seconds setting) above the aim's limit, and the planner lifts the limit to it, so a
// pick-up whose path adds 20 s under a 15 s limit is not "over the limit": it lost to a line that scores more.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

const script = `
stub.login()
local RR = HopHopQuest.UI.RoutingReport
local a = { limit = 15, trigger = 3, free = 5 }
local last = { first = 2, lines = { { score = 6, secs = 20, allow = 20 }, { score = 38, secs = 0 } } }
local plain = { score = 6, secs = 20 }
emit({ pickUp = RR.WhyObjective(1, last.lines[1], last, a), same = RR.WhyObjective(1, plain, last, a),
	first = RR.WhyObjective(2, last.lines[2], last, a) })`;

const out = runAddon({ stubs: ['stub_world.lua'], addons: ['HopHopQuest'], script }).emitted[0];

test('a pick-up inside its own budget loses to a better path, not to the limit', () => {
	assert.match(out.pickUp, /lost: the best path through objective 2 scores 38\.0 a minute against 6\.0/, out.pickUp);
});

test('a line with no budget of its own over the setting limit is still over the limit', () => {
	assert.match(out.same, /its path adds 20\.0 s, over the limit of 15 s/, out.same);
});

test('the line that starts the best path says so', () => {
	assert.equal(out.first, ' · starts the best path');
});
