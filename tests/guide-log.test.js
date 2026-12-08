'use strict';
// The change logs of the routing report (addon/HopHopQuest/Core/GuideLog.lua, Core/Course/Stats.lua, Course.Note's lazy
// numbers) and the report sections that read them (UI/RoutingReportGuides.lua, RoutingReportLive.lua,
// RoutingReportCost.lua). Real Core on the world stub; the report on the UI stub.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

function core(script) {
	return runAddon({
		stubs: ['stub_world.lua'],
		addons: [{ name: 'HopHopQuest', files: ['Core/Core.xml'] }],
		script: `stub.login()
local GL, C = HopHopQuest.GuideLog, HopHopQuest.Course
${script}`,
	}).emitted;
}

const STACKS = `
local function stack(...) return table.concat({ ... }, "\\n") end
local TAB = "Interface/AddOns/HopHopQuest/UI/GuideFrameTabs.lua:46: in function <Interface/AddOns/HopHopQuest/UI/GuideFrameTabs.lua:44>"
local SEL = "Interface/AddOns/HopHopQuest/Core/Engine.lua:11940: in function \`SelectTab'"
local FIRE = "Interface/AddOns/HopHopQuest/Core/Init.lua:760: in function \`Fire'"
local EVT = "Interface/AddOns/HopHopQuest/Core/Init.lua:812: in function \`dispatch'"
local CMD = "Interface/AddOns/HopHopQuest/Core/Commands.lua:255: in function \`Run'"
local EVAL = "Interface/AddOns/HopHopQuest/Core/Engine.lua:11621: in function \`evaluate'"
`;

test('who caused a change: a click on a window, a command, or the addon on its own', () => {
	const [out] = core(`${STACKS}
		local function who(...) local r = GL.Classify(GL.Frames(stack(...))) return { r.who, r.via or false } end
		emit({
			click = who(FIRE, SEL, TAB),
			command = who(FIRE, SEL, CMD),
			auto = who(SEL, EVAL, EVT),
			none = who(),
		})`);
	assert.deepEqual(out.click, ['click', 'Core/Engine.lua:11940 SelectTab < UI/GuideFrameTabs.lua:46']);
	assert.deepEqual(out.command, ['command', 'Core/Engine.lua:11940 SelectTab < Core/Commands.lua:255 Run']);
	assert.deepEqual(out.auto, ['auto', 'Core/Engine.lua:11940 SelectTab < Core/Engine.lua:11621 evaluate']);
	assert.deepEqual(out.none, ['auto', false]);
});

// A slash command's outermost HopHopQuest frame is the dispatcher (Core/Init.lua), which the stack rule reads as the addon's
// own: the command says it is the player's hand itself (GuideLog.As), and the mark ends with the command, even an error.
test('a typed slash command reads as the player\'s own change, and only while it runs', () => {
	const [out] = core(`${STACKS}
		local RUN = "Interface/AddOns/HopHopQuest/Core/Init.lua:1665: in function \`RunCommand'"
		debugstack = function() return stack(FIRE, SEL, RUN) end
		HopHopQuest.RegisterCommand("zzmove", function() HopHopQuest.Fire("STEP_CHANGED", 7) end, "", true)
		HopHopQuest.RegisterCommand("zzfail", function() error("boom") end, "", true)
		HopHopQuest.RunCommand("zzmove")
		pcall(HopHopQuest.RunCommand, "zzfail")
		HopHopQuest.Fire("STEP_CHANGED", 8)
		local s = GL.StepEntries()
		emit({ who = { s[1] and s[1].who, s[2] and s[2].who }, now = GL.Who().who })`);
	assert.deepEqual(out.who, ['command', 'auto'], 'the command is the player\'s, the next change is not');
	assert.equal(out.now, 'auto');
});

test('a guide change and a step change are logged with who, where and why; a repeat folds', () => {
	const [out] = core(`${STACKS}
		debugstack = function() return stack(FIRE, SEL, TAB) end
		HopHopQuest.Fire("GUIDE_CHANGED", "forever/horde/01-durotar")
		GL.Because("the guide ended and the next one opened by itself")
		debugstack = function() return stack(FIRE, EVAL, EVT) end
		HopHopQuest.Fire("GUIDE_CHANGED", "forever/horde/02-barrens")
		HopHopQuest.Fire("GUIDE_CHANGED", "forever/horde/02-barrens")
		HopHopQuest.Fire("GUIDE_CHANGED", "forever/horde/02-barrens")
		HopHopQuest.Fire("STEP_CHANGED", 7)
		local g, s = GL.Entries(), GL.StepEntries()
		emit({ g = g, s = s, recent = GL.Recent() ~= nil, text = GL.Describe(g[2]) })`);
	assert.equal(out.g[2].n, 2, 'the same change again folds into one entry');
	assert.equal(out.g.length, 3, 'the reason belongs to one change, so the third is its own entry');
	assert.equal(out.g[0].who, 'click');
	assert.equal(out.g[0].to, 'forever/horde/01-durotar');
	assert.ok(out.g[0].via.startsWith('Core/Engine.lua:11940 SelectTab'));
	assert.equal(out.g[1].who, 'auto');
	assert.equal(out.g[1].from, 'forever/horde/01-durotar');
	assert.equal(out.g[1].why, 'the guide ended and the next one opened by itself');
	assert.equal(out.g[2].why, undefined);
	assert.equal(out.s.length, 1);
	assert.equal(out.s[0].to, 7);
	assert.equal(out.s[0].who, 'auto');
	assert.equal(out.recent, true);
	assert.match(out.text, /the addon on its own, the guide ended/);
});

test('a step change takes the caller\'s reason, and a planner moving the view says which one and why', () => {
	const [out] = core(`${STACKS}
		debugstack = function() return stack(FIRE, EVAL, EVT) end
		GL.Because("Reset everything: the guide was placed again")
		HopHopQuest.Fire("STEP_CHANGED", 3)
		-- A planner's move of the view (Own.move) names the planner and its reason for the change that follows.
		C.Move("reorder", "view", 4, "showing the step that walks least", function() return true end)
		HopHopQuest.Fire("STEP_CHANGED", 4)
		HopHopQuest.Fire("STEP_CHANGED", 5)
		-- A guide change takes the reason first: the step change after it has none to repeat.
		GL.Because("Start guide: the pick for this character")
		HopHopQuest.Fire("GUIDE_CHANGED", "forever/horde/01-durotar")
		HopHopQuest.Fire("STEP_CHANGED", 1)
		local s, g = GL.StepEntries(), GL.Entries()
		emit({ why = { s[1].why or false, s[2].why or false, s[3].why or false, s[4].why or false }, guide = g[1].why })`);
	assert.deepEqual(out.why, [
		'Reset everything: the guide was placed again',
		'the reorder planner: showing the step that walks least',
		false,
		false,
	]);
	assert.equal(out.guide, 'Start guide: the pick for this character');
});

test('with the routing report switch off nothing is logged and no stack is read', () => {
	const [out] = core(`${STACKS}
		local reads = 0
		debugstack = function() reads = reads + 1 return "" end
		HopHopQuest.Set("fork.routingReport", false)
		HopHopQuest.Fire("GUIDE_CHANGED", "a")
		HopHopQuest.Fire("STEP_CHANGED", 2)
		emit({ n = #GL.Entries(), steps = #GL.StepEntries(), reads = reads })`);
	assert.deepEqual(out, { n: 0, steps: 0, reads: 0 });
});

test('the log keeps its last 40 changes', () => {
	const [out] = core(`for i = 1, 60 do HopHopQuest.Fire("GUIDE_CHANGED", "g" .. i) end
		local e = GL.Entries()
		emit({ n = #e, first = e[1].to, last = e[#e].to })`);
	assert.deepEqual(out, { n: 40, first: 'g21', last: 'g60' });
});

test('an answer repeated each poll builds nothing and stamps no clock string; the numbers refresh every 2 s', () => {
	const [out] = core(`local calls = 0
		local function detail(arg) calls = calls + 1 return { score = { n = calls } } end
		C.Note("reorder", "kept", detail, nil, "x")
		for _ = 1, 15 do stub.advance(0.1) C.Note("reorder", "kept", detail, nil, "x") end -- 1.5 s of polls
		stub.advance(1)
		C.Note("reorder", "kept", detail, nil, "x")
		local e = C.Log()[1]
		emit({ calls = calls, n = e.n, entries = #C.Log(), wall = type(e.wall), clock = e.clock == nil, text = C.Clock(e) ~= nil, score = e.score.n })`);
	assert.equal(out.entries, 1);
	assert.equal(out.n, 17);
	assert.equal(out.wall, 'number');
	assert.equal(out.clock, true, 'no clock string is made per poll');
	assert.equal(out.text, true, 'the report writes it on demand');
	assert.equal(out.calls, 2, 'the new entry, then the first poll 2 s later');
	assert.equal(out.score, 2);
});

test('the planner cost rows count runs and time, with plain counts beside them', () => {
	const [out] = core(`local S = C.Stats
		for _ = 1, 3 do local t0 = S.Begin() stub.now = stub.now + 0.005 S.End("reorder poll", t0) end
		S.Count("kept answer") S.Count("kept answer", 4)
		local rows = S.Rows()
		local before = #rows
		HopHopQuest.Set("fork.routingReport", false)
		local t0 = S.Begin()
		S.End("reorder poll", t0) S.Count("kept answer")
		local after = S.Rows()
		S.Clear()
		emit({ rows = rows, noTimer = t0 == nil, after = { after[1].n, after[2].n }, cleared = S.Rows()[1].n })`);
	const poll = out.rows.find((r) => r.name === 'reorder poll');
	assert.equal(poll.n, 3);
	assert.equal(poll.timed, true);
	assert.ok(poll.total >= 14 && poll.total <= 16, `three runs of 5 ms (${poll.total})`);
	assert.equal(poll.slow, 3, '5 ms is over the slow mark of 4');
	const kept = out.rows.find((r) => r.name === 'kept answer');
	assert.deepEqual([kept.n, kept.timed], [5, false]);
	assert.equal(out.noTimer, true, 'switched off: no clock read');
	assert.deepEqual(out.after, [5, 3], 'switched off: nothing counted');
	assert.equal(out.cleared, 0);
});

// ---- the report sections, on the UI stub ----

const FILES = ['Core/Core.xml', 'Theme/Theme.xml', 'UI/UI.xml'];

function report(script) {
	const [out] = runAddon({
		stubs: ['stub_ui.lua'],
		addons: [{ name: 'HopHopQuest', files: FILES }],
		script: `uistub.install()
stub.login()
local RR = HopHopQuest.UI.RoutingReport
local state = {
	reorder = { on = false, olderOn = false, live = 3, take = 20, switch = 30, release = 5 },
	aim = { on = false, limit = 15, trigger = 3, release = 1.5, margin = 1.3, free = 3 },
	arrowFrom = "guide",
}
HopHopQuest.Engine.RoutingState = function() return state end
${script}
emit({ lines = RR.Lines() })`,
	}).emitted;
	return out.lines;
}

test('the report says who moved the guide and the steps, and where from', () => {
	const lines = report(`${STACKS}
		debugstack = function() return stack(FIRE, SEL, TAB) end
		HopHopQuest.Fire("GUIDE_CHANGED", "lookup/pickup/ruins-of-lordaeron")
		debugstack = function() return stack(FIRE, EVAL, EVT) end
		HopHopQuest.Fire("STEP_CHANGED", 134)`);
	const text = lines.join('\n');
	assert.ok(text.includes('Who moved things: guide changes: 1 by you (a click) · step changes: 1 by the addon on its own'), text);
	const g = lines.find((l) => l.includes('from no guide to lookup/pickup/ruins-of-lordaeron'));
	assert.ok(g && g.includes('you (a click) via Core/Engine.lua:11940 SelectTab < UI/GuideFrameTabs.lua:46'), g);
	const s = lines.find((l) => l.includes('step 134') && l.includes('the addon on its own'));
	assert.ok(s && s.includes('via Core/Engine.lua:11621 evaluate'), s);
});

test('a step change in the report says guide step, and why when the caller gave a reason', () => {
	const lines = report(`${STACKS}
		local GL = HopHopQuest.GuideLog
		debugstack = function() return stack(FIRE, SEL, TAB) end
		GL.Because("Reset everything: the guide was placed again")
		HopHopQuest.Fire("STEP_CHANGED", 3)
		debugstack = function() return stack(FIRE, EVAL, EVT) end
		HopHopQuest.Fire("STEP_CHANGED", 4)`);
	const first = lines.find((l) => l.includes('guide step 3') && l.includes('you (a click)'));
	assert.ok(first && first.includes('no guide to guide step 3') === false && first.includes('because Reset everything: the guide was placed again'), first);
	const second = lines.find((l) => l.includes('guide step 3 to guide step 4'));
	assert.ok(second && second.includes('the addon on its own') && !second.includes('because'), second);
});

test('the Live order section says the switch is off, and what the last solve chose when it is on', () => {
	const off = report('');
	assert.ok(off.includes('Live order switch: off (My features, Routing and arrow) · the older Step reorder is off'), off.join('\n'));
	const on = report(`
		state.reorder.liveOrder, state.reorder.on, state.reorder.why = true, true, "showing the step that walks least"
		state.reorder.ledGoal = { kind = "accept", quest = 356, step = 1 }
		state.reorder.window = { { step = 1, kind = "accept", quest = 356, ready = true, quests = 1 }, { step = 1, kind = "kill", quest = 356, ready = true, quests = 1 }, { step = 2, kind = "turnin", quest = 356, ready = true, quests = 1 } }
		state.reorder.last = { ago = 2, n = 3, order = { 1, 1, 2 }, unit = { 3, 1, 2 }, base = 100, cost = 90, saved = 4.2, per = 1, evals = 41 }`);
	const line = on.find((l) => l.startsWith('Live order best:'));
	assert.equal(line, 'Live order best: 1 turnin q356 (step 2) · 2 accept q356 (step 1) · 3 kill q356 (step 1) · saves 4.2 s over the guide\'s order · 41 orders measured · measured 2 s ago');
	const head = on.find((l) => l.startsWith('Live order switch: on'));
	assert.equal(head, 'Live order switch: on · why: showing the step that walks least · 3 goals in the window · the arrow leads to accept q356 (step 1)');
});

test('the Planner cost row says when its longest run came, so a hitch at login reads apart from one in play', () => {
	const lines = report(`local S = HopHopQuest.Course.Stats
		local clock = 0
		debugprofilestop = function() return clock end
		local t0 = S.Begin() clock = clock + 48 S.End("While-here poll", t0)
		stub.advance(300)
		t0 = S.Begin() clock = clock + 2 S.End("While-here poll", t0)`);
	const row = lines.find((l) => l.startsWith('  While-here poll:'));
	assert.match(row, /^  While-here poll: 2 runs, 25\.00 ms each, longest 48\.00 ms \(\d+:\d\d ago\), 1 slow$/, row);
});

test('the report has a Planner cost section that Clear routing report empties', () => {
	const lines = report(`local S = HopHopQuest.Course.Stats
		local t0 = S.Begin() S.End("reorder poll", t0)
		S.Count("live answer kept from the last solve", 2)`);
	const i = lines.indexOf('Planner cost (ms; a slow run is over 4 ms):');
	assert.ok(i > 0, lines.join('\n'));
	assert.match(lines[i + 1], /^  live answer kept from the last solve: 2 times$/);
	assert.match(lines[i + 2], /^  reorder poll: 1 run, \d+\.\d\d ms each, longest \d+\.\d\d ms( \(just now\))?, 0 slow$/);
	const after = report(`local S = HopHopQuest.Course.Stats
		local t0 = S.Begin() S.End("reorder poll", t0)
		RR.Clear()
		RR.Clear = nil`);
	assert.ok(after.some((l) => /reorder poll: 0 runs/.test(l)), after.join('\n'));
});
