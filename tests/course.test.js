'use strict';
// The Course (addon/Polestar/Core/Course/*.lua, docs/COURSE.md): the one door for planned moves of the arrow and the
// step, the index of a guide, the registry of sources and the snapshot. The Engine's own writers going through the
// door are checked in the Rust harness (engine-course.rs). Real Core manifest, stub world.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

function run(script, fork = '') {
	return runAddon({
		stubs: ['stub_world.lua'],
		saved: { Polestar: `PolestarDB = { schema = 1, settings = { fork = { ${fork} } } }` },
		addons: [{ name: 'Polestar', files: ['Core/Core.xml'] }],
		script: `local C = Polestar.Course
stub.login()
${script}`,
	}).emitted;
}

test('a move runs its write, says who made it, and is logged', () => {
	const [out] = run(`
		local ran = 0
		local ok, res = C.Move("reorder", "view", 5, "the step that walks least", function() ran = ran + 1 return "x" end)
		local log = C.Log()
		emit({ ok = ok, res = res, ran = ran, n = #log, e = log[1] })`);
	assert.equal(out.ok, true);
	assert.equal(out.res, 'x');
	assert.equal(out.ran, 1);
	assert.equal(out.n, 1);
	assert.deepEqual([out.e.who, out.e.what, out.e.arg, out.e.why, out.e.result], ['reorder', 'view', '5', 'the step that walks least', 'done']);
});

test('a write that says it could not write is logged as failed and takes no claim', () => {
	const [out] = run(`
		local ok = C.Move("aim", "aim", { quest = 7 }, "took a line", function() return false end)
		emit({ ok = ok, e = C.Log()[1], holder = C.Holder() and C.Holder().who or false })`, 'courseClaims = true');
	assert.equal(out.ok, false);
	assert.equal(out.e.result, 'failed');
	assert.equal(out.e.arg, 'quest 7');
	assert.equal(out.holder, false);
});

test('with the claims off, two planners both move and the log names the earlier holder', () => {
	const [out] = run(`
		C.Move("reorder", "view", 5, "a", function() end)
		local ok = C.Move("aim", "aim", { quest = 1 }, "b", function() end)
		emit({ ok = ok, claims = C.ClaimsOn(), e = C.Log()[2] })`, 'courseClaims = false');
	assert.equal(out.claims, false);
	assert.equal(out.ok, true);
	assert.equal(out.e.heldBy, 'reorder');
});

test('with the claims on, a planner is refused while another holds the arrow, and the write does not run', () => {
	const [out] = run(
		`
		C.Move("reorder", "view", 5, "a", function() end)
		local ran = false
		local ok = C.Move("nextstop", "trip", { name = "Inn" }, "b", function() ran = true end)
		emit({ ok = ok, ran = ran, e = C.Log()[2], holder = C.Holder().who })`,
		'courseClaims = true'
	);
	assert.equal(out.ok, false);
	assert.equal(out.ran, false);
	assert.equal(out.e.result, 'refused');
	assert.equal(out.e.heldBy, 'reorder');
	assert.equal(out.holder, 'reorder');
});

test('the player is never refused and takes the claim; a release always runs', () => {
	const [out] = run(
		`
		C.Move("reorder", "view", 5, "a", function() end)
		local player = C.Move("player", "aim", { quest = 1 }, "clicked", function() end)
		local who1 = C.Holder().who
		local released = C.Move("aim", "aim", nil, "let go", function() end)
		local who2 = C.Holder() and C.Holder().who or false
		emit({ player = player, who1 = who1, released = released, who2 = who2 })`,
		'courseClaims = true'
	);
	assert.equal(out.player, true);
	assert.equal(out.who1, 'player');
	assert.equal(out.released, true);
	assert.equal(out.who2, 'player', 'a release by another planner does not drop the holder\'s claim');
});

test('a line the arrow takes rides on the step on screen, and the step\'s claim is back when the line goes', () => {
	// The Thunder Bluff report of 2026-12-02: the arrow that takes lines was refused twice a second while the step
	// reorder held the step. A line on the way is part of the reorder's plan: it rides on the step's claim.
	const [out] = run(
		`
		C.Move("reorder", "view", 5, "a", function() end, function() return true end)
		local asked = C.Blocker("aim", "aim") == nil
		local took = C.Move("aim", "aim", { quest = 1 }, "b", function() end, function() return true end)
		local during = C.Holder().who
		local trip = C.Blocker("nextstop", "trip") and C.Blocker("nextstop", "trip").who or false
		C.Move("aim", "aim", nil, "c", function() end)
		emit({ asked = asked, took = took, during = during, trip = trip, after = C.Holder() and C.Holder().who or false })`,
		'courseClaims = true'
	);
	assert.deepEqual(out, { asked: true, took: true, during: 'aim', trip: 'aim', after: 'reorder' });
});

test('a release by the holder frees the arrow for the next planner', () => {
	const [out] = run(
		`
		C.Move("reorder", "view", 5, "a", function() end)
		C.Move("reorder", "view", nil, "back", function() end)
		local ok = C.Move("aim", "aim", { quest = 1 }, "b", function() end)
		emit({ ok = ok })`,
		'courseClaims = true'
	);
	assert.equal(out.ok, true);
});

test('a claim whose move is gone is dropped, and a claim expires', () => {
	const [out] = run(
		`
		local alive = true
		C.Move("reorder", "view", 5, "a", function() end, function() return alive end)
		local held = C.Move("nextstop", "trip", { name = "Inn" }, "b", function() end)
		alive = false
		local freed = C.Move("nextstop", "trip", { name = "Inn" }, "c", function() end)
		C.Clear()
		C.Move("reorder", "view", 5, "d", function() end)
		stub.advance(C.CLAIM_SECS + 1)
		local expired = C.Move("nextstop", "trip", { name = "Inn" }, "e", function() end)
		emit({ held = held, freed = freed, expired = expired })`,
		'courseClaims = true'
	);
	assert.deepEqual(out, { held: false, freed: true, expired: true });
});

test('with the routing report switch off nothing is logged and the move still runs', () => {
	const [out] = run(`
		local ran = false
		local ok = C.Move("reorder", "view", 5, "a", function() ran = true end)
		emit({ ok = ok, ran = ran, n = #C.Log() })`, 'routingReport = false');
	assert.deepEqual(out, { ok: true, ran: true, n: 0 });
});

test('the log keeps the latest 32 decisions only', () => {
	const [out] = run(`
		for i = 1, C.MAX + 7 do C.Move("reorder", "view", i, "n", function() end) end
		local log = C.Log()
		emit({ n = #log, first = log[1].arg, last = log[#log].arg })`);
	assert.deepEqual(out, { n: 32, first: '8', last: '39' });
});

test('a move keeps what the planner weighed: offers, numbers and what it wrote, as plain copies', () => {
	const [out] = run(`
		local junk = {}
		C.Move("aim", "aim", { quest = 7, t = "work" }, "took a line", function() end, nil, {
			offers = {
				{ source = "aim", id = "q:7", xp = 3.5, walk = 6, score = 4.2, chain = 5, verdict = "won", name = "Hogger", tbl = junk },
				{ source = "aim", id = "q:9", xp = 1, walk = 12, score = 0.8, verdict = "lost" },
			},
			score = { best = 4.2, limit = 15, bad = junk },
			wrote = { yards = 40, step = 12 },
		})
		local e = C.Log()[1]
		emit({ offers = e.offers, score = e.score, wrote = e.wrote })`);
	assert.deepEqual(out.offers[0], { source: 'aim', id: 'q:7', xp: 3.5, walk: 6, score: 4.2, chain: 5, verdict: 'won' });
	assert.equal(out.offers[1].verdict, 'lost');
	assert.deepEqual(out.score, { best: 4.2, limit: 15 });
	assert.deepEqual(out.wrote, { quest: 7, kind: 'work', yards: 40, step: 12 });
});

test('a step shown is written as its step, a release as going back, and a refusal writes nothing', () => {
	const [out] = run(
		`
		C.Move("reorder", "view", 5, "a", function() end)
		C.Move("nextstop", "trip", { name = "Inn" }, "b", function() end)
		C.Move("reorder", "view", nil, "c", function() end)
		emit({ log = C.Log() })`,
		'courseClaims = true'
	);
	assert.deepEqual(out.log[0].wrote, { step: 5 });
	assert.equal(out.log[1].result, 'refused');
	assert.equal(out.log[1].wrote, undefined);
	assert.deepEqual(out.log[2].wrote, { released: true });
});

test('an answer that moved nothing is logged once and counts the polls that gave it again', () => {
	const [out] = run(`
		C.Note("aim", "holding the line it took", { score = { best = 2 } })
		C.Note("aim", "holding the line it took", { score = { best = 3 } })
		C.Note("reorder", "the guide's own order walks least")
		C.Note("aim", "holding the line it took")
		C.Note("aim", "no objective lines to weigh")
		local log = C.Log()
		emit({ n = #log, log = log, last = C.Last("aim").why, none = C.Last("trip") == nil })`);
	// Each planner folds its own repeated answer, even with another planner's answer between.
	assert.deepEqual(
		out.log.map((e) => [e.who, e.result, e.n]),
		[
			['aim', 'kept', 3],
			['reorder', 'kept', 1],
			['aim', 'kept', 1],
		]
	);
	assert.equal(out.last, 'no objective lines to weigh');
	assert.equal(out.none, true);
});

test('Note logs nothing with the routing report switch off', () => {
	const [out] = run('C.Note("aim", "x") emit({ n = #C.Log() })', 'routingReport = false');
	assert.equal(out.n, 0);
});

test('ClearLog forgets the decisions and keeps the claim; Clear forgets both', () => {
	const [out] = run(`
		C.Move("reorder", "view", 5, "a", function() end)
		C.Note("aim", "b")
		C.ClearLog()
		local n1, held1 = #C.Log(), C.Holder() ~= nil
		C.Clear()
		emit({ n1 = n1, held1 = held1, n2 = #C.Log(), held2 = C.Holder() ~= nil })`);
	assert.deepEqual(out, { n1: 0, held1: true, n2: 0, held2: false });
});

test('a walk-away rests an offer until the live step changes, a second one in the zone for the zone', () => {
	const [out] = run(`
		local STEP, ZONE = 5, "The Barrens"
		Polestar.Engine.GetLiveStep = function() return STEP end
		GetRealZoneText = function() return ZONE end
		local id = "q:95494:work"
		local none = C.Rested(id)
		C.Walked(id, "walked away")
		local r1, scope1 = C.Rested(id)
		STEP = 6
		local afterStep = C.Rested(id)
		C.Walked(id, "walked away")
		STEP = 7
		local r2, scope2 = C.Rested(id)
		ZONE = "Durotar"
		local afterZone = C.Rested(id)
		C.Walked(id)
		STEP = 8
		local fresh = C.Rested(id)
		emit({ none = none, r1 = r1, scope1 = scope1, afterStep = afterStep, r2 = r2, scope2 = scope2, afterZone = afterZone, fresh = fresh,
			rested = C.Last("course").result, list = C.Rests() })`);
	assert.deepEqual(out, { none: false, r1: true, scope1: 'step', afterStep: false, r2: true, scope2: 'area', afterZone: false, fresh: false, rested: 'rested', list: {} });
});

test('a rest follows the live step: a pin or a Next press moves the shown step and ends nothing', () => {
	const [out] = run(`
		local LIVE, SHOWN = 5, 5
		Polestar.Engine.GetLiveStep = function() return LIVE end
		Polestar.Engine.GetStepIndex = function() return SHOWN end
		local id = "q:95494:work"
		C.Walked(id, "walked away")
		SHOWN = 12
		local pinned = C.Rested(id)
		LIVE = 6
		local moved = C.Rested(id)
		emit({ pinned = pinned, moved = moved })`);
	assert.deepEqual(out, { pinned: true, moved: false });
});

test('a timed rest ends on time, and a weaker rest never replaces a stronger one', () => {
	const [out] = run(`
		Polestar.Engine.GetLiveStep = function() return 5 end
		C.Rest("q:1:work", "time", nil, 30)
		local a = C.Rested("q:1:work")
		stub.advance(29)
		local b = C.Rested("q:1:work")
		stub.advance(2)
		local c = C.Rested("q:1:work")
		C.Rest("q:2:work", "area")
		local weaker = C.Rest("q:2:work", "time")
		local _, scope = C.Rested("q:2:work")
		emit({ a = a, b = b, c = c, weaker = weaker, scope = scope, bad = C.Rest(5, "time"), nope = C.Rest("x", "forever") })`);
	assert.deepEqual(out, { a: true, b: true, c: false, weaker: false, scope: 'area', bad: false, nope: false });
});

test('with the claims switch off a walk-away rests for the REST_SECS only, and a Recalibrate clears every rest', () => {
	const [off] = run(
		`
		C.Walked("q:1:work")
		local a, scope = C.Rested("q:1:work")
		stub.advance(C.REST_SECS + 1)
		emit({ a = a, scope = scope, b = C.Rested("q:1:work") })`,
		'courseClaims = false'
	);
	assert.deepEqual(off, { a: true, scope: 'time', b: false });
	const [on] = run(`
		C.Rest("q:1:work", "area")
		local before = C.Rested("q:1:work")
		Polestar.Fire("RECALIBRATED")
		emit({ before = before, after = C.Rested("q:1:work") })`);
	assert.deepEqual(on, { before: true, after: false });
});

test('the scorer: one work model for every kind of work, the units left of an objective, and the value split', () => {
	const [out] = run(`
		local S = C.Score
		local k, e = S.Units("kill", 10)
		local k2 = S.Units("collect")
		local k3 = S.Units("use")
		local k4, e4 = S.Units("turnin")
		local k5, e5 = S.Units("goto")
		emit({
			work = { S.Work(10, 0), S.Work(0, 2), S.Work(1, 0) },
			units = { k, e, k2, k3, k4, e4, k5, e5 },
			left = { S.Remaining({ { numRequired = 10, numFulfilled = 8 }, { numRequired = 1, numFulfilled = 0 } }),
				S.Remaining({ { numRequired = 5, numFulfilled = 5, finished = true } }), S.Remaining(nil) },
			value = { S.Value(1350, 29500, 1, 2.5), S.Value(1350, 29500, 3, 2.5), S.Value(nil, 100, 1, 2.5), S.Value(1000, 10000, 1, 2.5, 1.25, 1.5) },
			share = select(2, S.Value(1000, 10000, 3, 2.5, 1.25, 1.5)),
			noXp = S.QuestXp(7, 20) == nil, xp = (function() GetQuestLogRewardXP = function() return 1350 end return S.QuestXp(7, 20) end)(),
		})`);
	assert.deepEqual(out.work, [150, 60, 15]);
	assert.deepEqual(out.units, [10, 0, 1, 1, 0, 1, 0, 0]);
	assert.deepEqual(out.left, [3, 1, 1]);
	assert.ok(Math.abs(out.value[0] - 4.576) < 0.01, out.value);
	assert.ok(Math.abs(out.value[1] - 1.525) < 0.01, out.value);
	assert.equal(out.value[2], 2.5);
	assert.ok(Math.abs(out.value[3] - 18.75) < 0.01, out.value);
	assert.equal(out.share, 10, 'the share alone: no split, no multiplier');
	assert.equal(out.noXp, true);
	assert.equal(out.xp, 1350);
});

test('the claims switch starts on and the log follows the routing report switch', () => {
	const [out] = run('emit({ log = C.On(), claims = Polestar.Fork.On("courseClaims") })');
	assert.deepEqual(out, { log: true, claims: true });
	const [off] = run('emit({ claims = Polestar.Fork.On("courseClaims") })', 'courseClaims = false');
	assert.equal(off.claims, false);
});

const GUIDE = `
local guide = { id = "t/g", steps = {
	{ title = "A", goals = { { t = "accept", quest = 10, pre = { 9 } } } },
	{ title = "B", goals = { { t = "kill", quest = 10, count = 4 }, { t = "collect", quest = 10, count = 2 } } },
	{ title = "C", goals = { { t = "turnin", quest = 10 }, { t = "accept", quest = 11 } } },
	{ title = "D", goals = { { t = "goto", area = 379 } } },
	{ title = "E", goals = { { t = "goto", area = 379 } } },
	{ title = "F", goals = { { t = "fly", node = 5 } } },
	{ title = "G", when = { { k = "complete", q = 11 } }, goals = { { t = "turnin", quest = 11 } } },
	{ title = "H", goals = { { t = "kill", quest = 12, escort = true } } },
	{ title = "I", goals = { { t = "accept", quest = 13, limit = 600 } } },
} }
`;

test('the index lists each quest\'s accept, work, hand-in and prerequisites', () => {
	const [out] = run(`${GUIDE}
		local idx = C.Index.Of(guide)
		emit({ q10 = idx.quests[10], q11 = idx.quests[11] })`);
	assert.deepEqual(out.q10, { accept: [1, 1], turnin: [3, 1], work: [[2, 1], [2, 2]], pre: [9] });
	assert.deepEqual(out.q11, { accept: [3, 2], turnin: [7, 1], work: {} });
});

test('a step key is the first goal and does not change when steps move around it', () => {
	const [out] = run(`${GUIDE}
		local idx = C.Index.Of(guide)
		local before = { idx.keys[1], idx.keys[3], idx.keys[4], idx.keys[5] }
		table.insert(guide.steps, 1, { title = "New", goals = { { t = "accept", quest = 99 } } })
		local after = C.Index.Build(guide)
		emit({ before = before, same = after.byKey[before[2]], keys = { after.keys[1], after.keys[4] } })`);
	assert.deepEqual(out.before, ['accept:10', 'turnin:10', 'goto:379', 'goto:379#2']);
	assert.equal(out.same, 4, 'the hand-in step is step 4 now and still has its key');
	assert.deepEqual(out.keys, ['accept:99', 'turnin:10']);
});

test('a wall is a step the order cannot move', () => {
	const [out] = run(`${GUIDE}
		local idx = C.Index.Of(guide)
		emit({ walls = idx.walls })`);
	assert.deepEqual(out.walls, { 6: 'kind fly', 7: 'when', 8: 'escort', 9: 'timed' });
});

test('the index of a guide is built once and rebuilt after Forget', () => {
	const [out] = run(`${GUIDE}
		local a = C.Index.Of(guide)
		local same = C.Index.Of(guide) == a
		C.Index.Forget(guide)
		emit({ same = same, rebuilt = C.Index.Of(guide) ~= a, none = C.Index.Of(nil) == nil })`);
	assert.deepEqual(out, { same: true, rebuilt: true, none: true });
});

test('sources add offers; a switch that is off and a source that errors are left out', () => {
	const [out] = run(
		`
		C.AddSource({ id = "a", collect = function(snap, idx, out) out[#out + 1] = { id = "q:1:work", kind = "passed" } end })
		C.AddSource({ id = "b", switch = "courseClaims", collect = function(snap, idx, out) out[#out + 1] = { id = "q:2:work", kind = "log" } end })
		C.AddSource({ id = "c", collect = function() error("boom") end })
		local bad = C.AddSource({ id = 5 })
		local offers = C.Collect({}, {})
		C.AddSource({ id = "a", collect = function(snap, idx, out) out[#out + 1] = { id = "q:3:work" } end })
		emit({ bad = bad == nil, ids = (function() local t = {} for i, o in ipairs(offers) do t[i] = o.id .. ":" .. o.source end return t end)(), n = #C.Sources(), again = C.Collect({}, {})[1].id })`
,
		'courseClaims = false'
	);
	assert.equal(out.bad, true);
	assert.deepEqual(out.ids, ['q:1:work:a']);
	assert.equal(out.n, 3, 'a source with the same id replaces the earlier one');
	assert.equal(out.again, 'q:3:work');
});

test('what the sources listed is logged as one decision', () => {
	const [out] = run(`
		C.AddSource({ id = "a", collect = function(snap, idx, out) out[#out + 1] = { id = "q:1:work", value = 3, work = 20 } end })
		C.Collect({}, {})
		C.Collect({}, {})
		local log = C.Log()
		emit({ n = #log, e = log[1] })`);
	assert.equal(out.n, 1);
	assert.equal(out.e.result, 'offered');
	assert.equal(out.e.n, 2);
	assert.deepEqual(out.e.offers[0], { source: 'a', id: 'q:1:work', xp: 3, work: 20, verdict: 'offered' });
});

test('the snapshot reads the player, the log and the guide', () => {
	const [out] = run(`
		local w = stub.world
		w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
		w.setLevel(7)
		w.moveTo(1429, 50, 50)
		w.accept(7, { 10 })
		stub.advance(0.5)
		local s = C.Snapshot.Take()
		emit({ level = s.level, log7 = s.log[7] == true, log8 = s.log[8] == true, c = s.c, inCombat = s.inCombat, guide = s.guideId or false })`);
	assert.equal(out.level, 7);
	assert.equal(out.log7, true);
	assert.equal(out.log8, false);
	assert.equal(out.c, 0);
	assert.equal(out.inCombat, false);
	assert.equal(out.guide, false);
});

// The routing report's Course section (UI/RoutingReportCourse.lua), against Core, Theme, Nav and UI with the fakes
// of tests/lua/stub_ui.lua.
function report(script, fork = '') {
	return runAddon({
		stubs: ['stub_world.lua', 'stub_ui.lua'],
		saved: { Polestar: `PolestarDB = { schema = 1, settings = { fork = { ${fork} } } }` },
		addons: [{ name: 'Polestar', files: ['Core/Core.xml', 'Theme/Theme.xml', 'Nav/Nav.xml', 'UI/UI.xml'] }],
		script: `uistub.install({ noNav = true })
stub.login()
local C, UI = Polestar.Course, Polestar.UI
local function text() return table.concat(UI.RoutingReport.Lines(), "\\n") end
${script}`,
	}).emitted;
}

test('the routing report lists the Course switches, the holder and the latest decisions, and Clear forgets them', () => {
	const [out] = report(
		`
		uistub.setGuide(uistub.elwynn, 3)
		C.Move("reorder", "view", 5, "showing the step that walks least", function() end)
		C.Move("nextstop", "trip", { name = "Inn" }, "a trip", function() end)
		local before = text()
		UI.RoutingReport.Clear()
		emit({ before = before, after = text() })`,
		'courseClaims = true'
	);
	const line = (t, needle) => t.split('\n').find((l) => l.includes(needle));
	assert.ok(line(out.before, 'Course: log on, one planner holds the arrow on'), out.before);
	assert.ok(line(out.before, 'Course head: reorder (view)'), out.before);
	assert.ok(line(out.before, 'showing the step that walks least, step 5'), out.before);
	assert.ok(line(out.before, 'reorder view done 5: showing the step that walks least'), out.before);
	assert.ok(line(out.before, 'nextstop trip refused place: a trip (held by reorder)'), out.before);
	assert.ok(line(out.after, 'Course decisions: none yet'), out.after);
	// The claim is what the arrow does, not history: Clear routing report leaves it.
	assert.ok(line(out.after, 'Course head: reorder (view)'), out.after);
});

test('the routing report shows each decision with its numbers, offers, why one lost and what was written', () => {
	const [out] = report(`
		uistub.setGuide(uistub.elwynn, 3)
		C.Move("aim", "aim", { quest = 7, t = "work" }, "took a line", function() end, nil, {
			offers = {
				{ source = "aim", id = "q:7", xp = 3.5, walk = 6, score = 4.25, chain = 5, verdict = "won" },
				{ source = "aim", id = "q:9", xp = 1, walk = 12, score = 0.8, verdict = "lost" },
			},
			score = { best = 4.25, limit = 15, xpOrder = true },
			wrote = { step = 4, yards = 40 },
		})
		C.Note("reorder", "the guide's own order walks least")
		C.Note("reorder", "the guide's own order walks least")
		C.Move("reorder", "view", nil, "back", function() end)
		emit({ text = text() })`);
	const has = (needle) => assert.ok(out.text.includes(needle), needle + '\n' + out.text);
	has('Course decisions: the last 3, newest first (the log keeps 32)');
	has('aim aim done quest 7: took a line');
	has('numbers: best 4.2, limit 15, xpOrder yes');
	has('won q:7 (aim): xp 3.5, walk 6s, chain 5, score 4.2');
	has('lost q:9 (aim): xp 1, walk 12s, score 0.8, the best scores 4.2');
	has('wrote: step 4, quest 7, goal work, 40 yd away');
	has('reorder kept: the guide\'s own order walks least (2 polls in a row)');
	has('wrote: the arrow and the step went back to the guide\'s live step');
	// Newest first.
	assert.ok(out.text.indexOf('reorder view released') < out.text.indexOf('aim aim done'), out.text);
});

test('Standing reads the level facts of a guide once: ahead, in range, past the top, outgrown', () => {
	const [out] = run(`
		local S = C.Standing
		local G = { Levels = function(g) return g.lo, g.top end }
		local E = { Outgrown = function(g, p) return g.top ~= nil and (p.level or 1) >= g.top + 3 end }
		local function state(lo, top, level)
			local g = { lo = lo, top = top }
			local s = S.Level(g, { level = level }, E, G)
			return s .. (S.InReach(g, { level = level }, E, G) and "+" or "-")
		end
		emit({
			ahead = state(20, 30, 10), edge = state(11, 20, 10), inside = state(10, 20, 15),
			past = state(10, 20, 21), outgrown = state(10, 20, 23), none = state(nil, nil, 5),
		})`);
	assert.deepEqual(out, { ahead: 'ahead-', edge: 'in+', inside: 'in+', past: 'past+', outgrown: 'outgrown-', none: 'in+' });
});

test('Standing says whether a guide leads on here: outgrown, no arrow, another zone, or fits', () => {
	const [out] = run(`
		local S = C.Standing
		local E = { Outgrown = function(g, p) return g.old == true end }
		local function leads(g, wp, zone)
			local ok, code = S.Leads(g, { level = 20 }, wp, zone, E)
			return tostring(ok) .. ":" .. code
		end
		emit({
			fits = leads({}, { map = 1429 }, 1429), elsewhere = leads({}, { map = 1429 }, 1411), noZone = leads({}, { map = 1429 }, nil),
			old = leads({ old = true }, { map = 1429 }, 1429), nothing = leads({}, nil, 1429), noMap = leads({}, {}, 1429),
		})`);
	assert.deepEqual(out, { fits: 'true:fits', elsewhere: 'false:elsewhere', noZone: 'false:elsewhere', old: 'false:outgrown', nothing: 'false:nothing', noMap: 'false:nothing' });
});

test('the head is the move that holds the arrow: a copy with its reason and what it wrote, whatever the log and the claims say', () => {
	for (const fork of ['courseClaims = true', 'courseClaims = false', 'routingReport = false']) {
		const [out, out2] = run(
			`
			local none = C.Head()
			C.Move("aim", "aim", { quest = 7, t = "kill" }, "took a line", function() end, nil, { wrote = { line = "work", yards = 40 } })
			local head = C.Head()
			head.why = "changed"
			emit({ none = none == nil, head = C.Head(), log = #C.Log() })
			C.Move("aim", "aim", nil, "let go", function() end)
			emit({ gone = C.Head() == nil })`,
			fork
		);
		assert.equal(out.none, true, fork);
		assert.equal(out2.gone, true, fork);
		assert.deepEqual([out.head.who, out.head.what, out.head.why, out.head.quest, out.head.kind, out.head.line, out.head.yards], ['aim', 'aim', 'took a line', 7, 'kill', 'work', 40], fork);
		assert.equal(out.log, fork === 'routingReport = false' ? 0 : 1, fork);
	}
});
