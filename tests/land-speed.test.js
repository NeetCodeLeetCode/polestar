'use strict';
// Land speed (fork switch fork.landSpeed, addon/HopHopQuest/Nav/LandSpeed.lua): the travel planner times its walks at
// the speed the player keeps on land. The Barrens report (Tauren Druid, level 23, cat form with Feline Swiftness):
// the walk from the Crossroads to Ishamuhale beat the flight to Ratchet at a plain run already; a goal a little
// further east flew at a plain run and walks at the druid's speed. The planner runs on the shipped travel data
// (Nav/TravelData.lua) at world yards; LandSpeed and its report line on the world stub.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { plannerLua, luaLiteral } = require('../tools/lib/travel/route');
const { luaToJson } = require('../tools/lib/lua');
const { runAddon } = require('./helpers/lua');

// The Barrens' map frame from the Crossroads (51.5, 30.41) and Ratchet (63.12, 37.11) flight masters' world yards.
const barrens = (x, y) => ({ wx: -441.8 - (y - 30.41) * 67.58, wy: -2596.1 - (x - 51.5) * 101.28 });
const PLAYER = barrens(52.15, 31.0); // the report's spot in the Crossroads

// The planner's legs from the player to a Barrens goal: [kind, seconds]. measured: yards of the walking engine's
// own walk from the player to the goal (p.walkCost), as Nav/Walk.lua gives it.
function legs(goal, extra = {}, measured) {
	const to = barrens(goal.x, goal.y);
	const p = {
		c: 1, wx: PLAYER.wx, wy: PLAYER.wy, map: 1413,
		target: { c: 1, wx: to.wx, wy: to.wy, map: 1413, label: 'goal' },
		faction: 2, known: { 25: true, 80: true }, speed: 7, ...extra,
	};
	const walk = measured ? `p.walkCost = function(c, x, y, start) if start then return ${measured}, ${measured} end end` : '';
	const out = luaToJson({
		expr: `${plannerLua()}
local p = ${luaLiteral(p)}
${walk}
local route = ns.Nav.PlanRoute(p) or {}
local out = {}
for i, leg in ipairs(route) do out[i] = { leg.kind, math.floor(leg.seconds + 0.5) } end
return out`,
	});
	return Array.isArray(out) ? out : [];
}

test('the planner walks where the player is fast on land and a plain run flies', () => {
	const ishamuhale = { x: 59.95, y: 30.21 };
	assert.deepEqual(legs(ishamuhale), [['walk', 141]], 'the report: 792 yd at a plain run beat the flight to Ratchet');
	const east = { x: 61, y: 31 };
	assert.deepEqual(legs(east), [['walk', 14], ['fly', 54], ['walk', 83]], 'a plain run flies to Ratchet and walks back');
	assert.deepEqual(legs(east, { land: { walk: 9.1, straight: 9.1 } }), [['walk', 123]], 'cat form with Feline Swiftness walks');
});

test('straight lines take the capped speed, the walking engine\'s measured walks the full one', () => {
	const goal = { x: 59.95, y: 30.21 };
	const mount = { land: { walk: 11.2, straight: 9.8 } };
	assert.deepEqual(legs(goal, mount), [['walk', 101]], 'straight: 792 yd x1.25 at 9.8 yd/s');
	assert.deepEqual(legs(goal, mount, 900), [['walk', 80]], 'measured: 900 yd at 11.2 yd/s');
	assert.deepEqual(legs(goal, {}, 900), [['walk', 129]], 'measured at a plain run: 900 yd at 7 yd/s');
});

// LandSpeed on the world stub: a reading every walk() step while the player moves 5 yd, at the run speed RUN.
function land(script) {
	return runAddon({
		stubs: ['stub_world.lua'],
		before: `local w = stub.world
w.addMap(1413, { name = "The Barrens", c = 1, left = 3000, right = -7133, top = 3000, bottom = -3756 })
w.moveTo(1413, 52.15, 31.0)
RUN, SWIM = 7, false
function GetUnitSpeed(unit) if unit == "player" then return RUN, RUN, 0, 4.72 end end
function IsSwimming() return SWIM end`,
		addons: [{ name: 'HopHopQuest', files: ['Core/Core.xml', 'Nav/Nav.xml'] }],
		script: `stub.login()
LS = HopHopQuest.Nav.LandSpeed
X = 52.15
function walk(n) for _ = 1, n do X = X + 0.05; stub.world.moveTo(1413, X, 31.0); LS.Sample() end end
${script}`,
	}).emitted;
}

test('the speed kept on land is the median of the readings while moving, and the plan counts it', () => {
	const [out] = land(`local s = {}
RUN = 9.1; walk(10); s.early = { LS.State().samples, LS.Speeds() or false }
walk(10); local sp = LS.Speeds(); s.cat = { sp.walk, sp.straight, LS.Get() }
for _ = 1, 5 do LS.Sample() end -- standing still: no readings
SWIM = true; RUN = 4.72; walk(20); SWIM = false -- swimming: none either
s.kept = LS.State().samples
RUN = 7; walk(6); s.dash = LS.Get() -- a few plain-run readings do not move the median
RUN = 11.2; LS.Clear(); walk(20); sp = LS.Speeds(); s.mount = { sp.walk, sp.straight }
RUN = 7; LS.Clear(); walk(20); s.plain = LS.Speeds() or false
emit(s)`);
	assert.deepEqual(out, {
		early: [9, false],
		cat: [9.1, 9.1, 9.1],
		kept: 19,
		dash: 9.1,
		mount: [11.2, 9.8],
		plain: false,
	});
});

test('a speed held for 8 readings in a row is the speed kept at once; the median holds until then', () => {
	const [out] = land(`local s = {}
RUN = 7; walk(60)
RUN = 9.1; walk(7); s.seven = LS.Get() -- a form held for 7 readings: the median still says a plain run
walk(1); s.eight = LS.Get() -- the 8th: cat form counts
RUN = 7; walk(8); s.back = LS.Get() -- out of the form for 8 readings: a plain run again
emit(s)`);
	assert.deepEqual(out, { seven: 7, eight: 9.1, back: 7 });
});

test('the switch off keeps the readings but counts a plain run', () => {
	const [out] = land(`local s = {}
RUN = 9.1; walk(20)
s.on = LS.Speeds().walk
HopHopQuest.Set("fork.landSpeed", false)
s.off = { LS.Speeds() or false, LS.Get() or false }
walk(5)
s.offReadings = LS.State().samples
HopHopQuest.Set("fork.landSpeed", true)
s.back = LS.Get()
emit(s)`);
	assert.deepEqual(out, { on: 9.1, off: [false, false], offReadings: 19, back: 9.1 });
});

// The routing report's line (UI/RoutingReportSpeed.lua) against the real Core, Theme and UI (tests/lua/stub_ui.lua),
// with the readings fed straight in.
function reportLine(script) {
	const [out] = runAddon({
		stubs: ['stub_ui.lua'],
		addons: [{ name: 'HopHopQuest', files: ['Core/Core.xml', 'Theme/Theme.xml', 'UI/UI.xml', 'Nav/Nav.xml'] }],
		script: `local LS = HopHopQuest.Nav.LandSpeed
uistub.install() -- its own Nav fake: the real LandSpeed goes on it
stub.login()
HopHopQuest.Nav.LandSpeed = LS
local C = HopHopQuest.Compat
X, RUN = 0, 7
C.GetPlayerWorldPosition = function() return 1, X, 0 end
C.IsOnTaxi, C.IsSwimming = function() return false end, function() return false end
C.GetRunSpeed = function() return RUN end
function walk(n) for _ = 1, n do X = X + 5; LS.Sample() end end
local function line()
	for _, l in ipairs(HopHopQuest.UI.RoutingReport.Lines()) do if l:find("^Land speed") then return l end end
	return false
end
${script}
emit({ line = line() })`,
	}).emitted;
	return out.line;
}

test('the report says the run speed now, the speed kept on land and what the planner counts', () => {
	assert.equal(reportLine('RUN = 9.1; walk(4)'),
		'Land speed: on · run speed now 9.1 yd/s · 3 of 15 readings so far · the planner counts a plain run, 7.0 yd/s');
	assert.equal(reportLine('RUN = 9.1; walk(20)'),
		'Land speed: on · run speed now 9.1 yd/s · kept on land 9.1 yd/s (19 readings, 19 faster than a plain run) · the latest 9.1 yd/s held 19 readings in a row, so it counts at once · the planner counts 9.1 yd/s on measured walks and 9.1 yd/s on straight lines (plain run 7.0 yd/s, straight lines at most 9.8 yd/s)');
	assert.equal(reportLine('RUN = 11.2; walk(20); RUN = 7'),
		'Land speed: on · run speed now 7.0 yd/s · kept on land 11.2 yd/s (19 readings, 19 faster than a plain run) · the latest 11.2 yd/s held 19 readings in a row, so it counts at once · the planner counts 11.2 yd/s on measured walks and 9.8 yd/s on straight lines (plain run 7.0 yd/s, straight lines at most 9.8 yd/s)');
	assert.equal(reportLine('RUN = 7; walk(20)'),
		'Land speed: on · run speed now 7.0 yd/s · kept on land 7.0 yd/s (19 readings, 0 faster than a plain run) · the latest 7.0 yd/s held 19 readings in a row, so it counts at once · the planner counts a plain run, 7.0 yd/s');
	// The report of 2026-11-29: ninety plain readings, then cat form. The median holds back; a form held for 8 readings counts.
	assert.equal(reportLine('RUN = 7; walk(91); RUN = 9.1; walk(3)'),
		'Land speed: on · run speed now 9.1 yd/s · kept on land 7.0 yd/s (90 readings, 3 faster than a plain run) · the latest 9.1 yd/s held 3 readings in a row, the median counts until it holds 8 · the planner counts a plain run, 7.0 yd/s');
	assert.equal(reportLine('HopHopQuest.Set("fork.landSpeed", false)'), 'Land speed: off · the planner counts a plain run, 7.0 yd/s');
});
