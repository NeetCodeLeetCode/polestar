// The While-here walk checks ask the router through one door, Own.hereEstimate (Core/Engine.lua), which counts each plan
// it makes, and a poll ends its candidate checks once one candidate has planned (Own.hereRouteDue). A check that calls
// Nav.EstimateTravel on its own plans routes the gate cannot see: in a hub of hand-ins nine routes were planned in one
// poll, the longest poll of the STV report of 2026-12-05.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const SRC = fs.readFileSync(path.join(__dirname, '..', 'addon', 'HopHopQuest', 'Core', 'Engine.lua'), 'utf8');

test('only Own.hereEstimate asks the router for the budgeted walk-check estimate', () => {
	const calls = SRC.split('\n').filter((l) => /pcall\(nav\.EstimateTravel,[^)]*true, true\)/.test(l) && !/^\s*--/.test(l));
	assert.equal(calls.length, 1, `budgeted EstimateTravel calls besides the shared door:\n${calls.join('\n')}`);
	assert.match(calls[0], /local ok, seconds = pcall\(nav\.EstimateTravel, from, to, true, true\)/);
});

test('every poll tick that may show a new line waits for the route gate', () => {
	for (const fn of ['hereFlyTick', 'hereGatherTick', 'hereVendorTick']) {
		const m = SRC.match(new RegExp(`function Own\\.${fn}\\([^)]*\\)\\n([^\\n]*)`));
		assert.ok(m, `${fn} exists`);
		assert.match(m[1], /Own\.hereRouteDue\(\)/, `${fn} checks the gate first`);
	}
	assert.match(SRC, /while open > 0 and Own\.hereOnN < cap and Own\.hereRouteDue\(\) do/, 'the candidate loop checks the gate');
	assert.match(SRC, /function Own\.hereTick\(c, px, py\)\n\tOwn\.hereRoutesMade = 0/, 'each poll starts its count at zero');
});
