'use strict';
// One list says what a player can do by hand to the plan (GuideLog.MOVERS). The player log wraps every entry of it, and this
// test keeps the list whole: each name is an Engine function, each Engine function of that job is listed or named here with its
// reason, and the wrapped Engine writes one log entry per hand action, kind by kind.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { ROOT } = require('../tools/lib/paths');
const { movers, moverNames } = require('./helpers/movers');
const { runAddon } = require('./helpers/lua');

const ENGINE = fs.readFileSync(path.join(ROOT, 'addon', 'HopHopQuest', 'Core', 'Engine.lua'), 'utf8');
const engineFns = new Set([...ENGINE.matchAll(/^function Engine\.(\w+)\(/gm)].map((m) => m[1]));

// Engine functions whose name looks like a mover and that are not one, each with its reason.
const EXEMPT = {
	// A read: the list of skipped steps (upstream 0.4.5), not a move.
	SkippedSteps: 'reads the skipped steps; moves nothing',
	SkipBehind: 'a planner helper the guide calls on its own',
	StartingGuide: 'a query',
	StartGuide: 'opens a guide: the guide log reads it as a guide change',
	StartGate: 'a query',
	NextGuide: 'a query',
	SkipWarning: 'a query',
	SkippedEarlier: 'a query',
	SkippedOut: 'a query',
	SkipLoses: 'a query',
	CycleCandidate: 'moves the arrow between candidates, not the plan',
	CycleSpot: 'moves the arrow between spots, not the plan',
	CycleWaypoint: 'moves the arrow between waypoints, not the plan',
};
const LOOKS_LIKE_A_MOVER = /^(Skip|Unskip|Choose|Recalibrate|Reset|Sync|Undo|Redo|Cycle|Start|Goto|Prev|Next|Toggle)/;

test('every name in GuideLog.MOVERS is an Engine function, once', () => {
	const names = moverNames();
	assert.equal(new Set(names).size, names.length, 'a name is listed twice');
	assert.deepEqual(names.filter((n) => !engineFns.has(n)), []);
});

test('an Engine function that looks like a mover is listed or exempt with a reason', () => {
	const listed = new Set(moverNames());
	const unknown = [...engineFns].filter((n) => LOOKS_LIKE_A_MOVER.test(n) && !listed.has(n) && !(n in EXEMPT));
	assert.deepEqual(unknown, [], 'add it to GuideLog.MOVERS, or to EXEMPT here with its reason');
	assert.deepEqual(Object.keys(EXEMPT).filter((n) => listed.has(n) || !engineFns.has(n)), [], 'an exempt name is listed or gone');
});

test('every listed mover has a kind the player log knows', () => {
	for (const m of movers()) assert.ok(['step', 'skip', 'tick', 'act'].includes(m.kind), `${m.name}: ${m.kind}`);
});

test('a hand call of every "act" mover is one log entry', () => {
	const acts = movers().filter((m) => m.kind === 'act').map((m) => m.name);
	const [out] = runAddon({
		stubs: ['stub_world.lua'],
		addons: [{ name: 'HopHopQuest', files: ['Core/Core.xml'] }],
		script: `stub.login()
local PL, E = HopHopQuest.PlayerLog, HopHopQuest.Engine
debugstack = function() return "Interface/AddOns/HopHopQuest/UI/GuideFrame.lua:1: in function <x>" end
local names = { ${acts.map((n) => `"${n}"`).join(', ')} }
local seen = {}
for _, name in ipairs(names) do
	PL.Clear()
	pcall(E[name], 1, 1)
	local list = PL.Entries()
	seen[name] = #list
end
emit({ seen = seen })`,
	}).emitted;
	for (const n of acts) assert.equal(out.seen[n], 1, `${n} wrote ${out.seen[n]} entries`);
});

test('a mover that calls another mover writes one entry, and an error leaves the count right', () => {
	const [out] = runAddon({
		stubs: ['stub_world.lua'],
		addons: [{ name: 'HopHopQuest', files: ['Core/Core.xml'] }],
		script: `stub.login()
local PL = HopHopQuest.PlayerLog
debugstack = function() return "Interface/AddOns/HopHopQuest/UI/GuideFrame.lua:1: in function <x>" end
local E = {}
E.Inner = function() return true end
E.Outer = function() E.Inner() return "ok", 2 end
E.Boom = function() error("boom") end
local f = function() return { verb = "did it" } end
PL.Wrap(E, "Inner", "act", f)
PL.Wrap(E, "Outer", "act", f)
PL.Wrap(E, "Boom", "act", f)
PL.Clear()
local a, b = E.Outer()
local failed = not pcall(E.Boom)
E.Inner() -- after the error the next call is an outermost one again
emit({ a = a, b = b, n = #PL.Entries(), failed = failed })`,
	}).emitted;
	assert.deepEqual([out.a, out.b, out.failed], ['ok', 2, true]);
	assert.equal(out.n, 2, 'Outer and the later Inner, not Outer and its own Inner');
});
