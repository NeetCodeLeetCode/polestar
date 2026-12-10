'use strict';
// The player log (addon/HopHopQuest/Core/PlayerLog.lua) and its report block (UI/RoutingReportPlayer.lua): what the player
// did by hand, set against the guide's plan, with a plain verdict. Real Core on the world stub; the report on the UI stub.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

function core(script) {
	return runAddon({
		stubs: ['stub_world.lua'],
		addons: [{ name: 'HopHopQuest', files: ['Core/Core.xml'] }],
		script: `stub.login()
local PL = HopHopQuest.PlayerLog
${script}`,
	}).emitted;
}

const CLICK = `{ who = "click", via = "UI/GuideFrame.lua:4078" }`;

test('a step move is a look, and says where the plan stays', () => {
	const [out] = core(`
		local function v(f) local c, t = PL.Verdict("step", f) return { c, t } end
		emit({
			back = v({ from = 7, to = 5, live = 7, how = "back" }),
			ahead = v({ from = 7, to = 9, live = 7, how = "next" }),
			live = v({ from = 5, to = 7, live = 7, how = "next" }),
			bare = v({ from = 1, to = 2, how = "goto" }),
		})`);
	assert.equal(out.back[0], 'view');
	assert.match(out.back[1], /pressed Back: guide step 7 to guide step 5, 2 steps behind the live step 7/);
	assert.match(out.back[1], /plan stays at step 7/);
	assert.equal(out.ahead[0], 'view');
	assert.match(out.ahead[1], /1 step ahead|2 steps ahead of the live step 7.*nothing between is skipped/);
	assert.equal(out.live[0], 'plan');
	assert.equal(out.bare[0], 'view');
});

test('a quest in the log without auto-accept: on the plan, early, or off the guide', () => {
	const [out] = core(`
		local function v(kind, f) local c, t = PL.Verdict(kind, f) return { c, t } end
		emit({
			wanted = v("accept", { quest = 100, wanted = true }),
			early = v("accept", { quest = 101, listed = { guide = "g/a", step = 40 } }),
			off = v("accept", { quest = 5386, why = "no guide takes it" }),
			gone = v("abandon", { quest = 5386 }),
			goneListed = v("abandon", { quest = 101, listed = { guide = "g/a", step = 40 } }),
		})`);
	assert.equal(out.wanted[0], 'plan');
	assert.equal(out.early[0], 'choice');
	assert.match(out.early[1], /g\/a lists it at guide step 40/);
	assert.equal(out.off[0], 'off');
	assert.match(out.off[1], /quest 5386 entered the log/);
	assert.match(out.off[1], /Off the guide: no open guide takes this quest, so this is not an addon fault/);
	assert.match(out.off[1], /Auto-accept would have said: no guide takes it/);
	assert.equal(out.gone[0], 'off');
	assert.equal(out.goneListed[0], 'choice');
});

// "Off the guide" is claimed only when the route's one answer (RoutePlan.Planned) is false: a quest a later guide hands in, or a
// guide of the route works, is the player's early pick, and an answer the route cannot give is no accusation either.
test('a quest the route plans, or cannot judge, is not called off the guide', () => {
	const [out] = core(`
		local function v(kind, f) local c, t = PL.Verdict(kind, f) return { c, t } end
		emit({
			planned = v("accept", { quest = 5, planned = true }),
			unknown = v("accept", { quest = 6, planned = "unknown" }),
			off = v("accept", { quest = 7, planned = false }),
			goneKept = v("abandon", { quest = 5, planned = true }),
			goneUnknown = v("abandon", { quest = 6, planned = "unknown" }),
			goneOff = v("abandon", { quest = 7, planned = false }),
		})`);
	assert.equal(out.planned[0], 'choice');
	assert.match(out.planned[1], /the route plans it/);
	assert.equal(out.unknown[0], 'view');
	assert.match(out.unknown[1], /cannot say whether it plans it/);
	assert.equal(out.off[0], 'off');
	assert.equal(out.goneKept[0], 'choice');
	assert.match(out.goneKept[1], /The route still plans it/);
	assert.equal(out.goneUnknown[0], 'view');
	assert.equal(out.goneOff[0], 'off');
});

test('the quest the player takes by hand carries the route\'s planned answer into the log', () => {
	const [out] = core(`
		HopHopQuest.RoutePlan.Planned = function(q) if q == 5 then return true elseif q == 6 then return nil end return false end
		debugstack = function() return "Interface/AddOns/HopHopQuest/UI/GuideFrame.lua:1: in function <x>" end
		PL.Clear()
		stub.fire("QUEST_ACCEPTED", 1, 5)
		stub.fire("QUEST_ACCEPTED", 2, 6)
		stub.fire("QUEST_ACCEPTED", 3, 7)
		local list = PL.Entries()
		emit({ classes = { list[1] and list[1].class, list[2] and list[2].class, list[3] and list[3].class } })`);
	assert.deepEqual(out.classes, ['choice', 'view', 'off']);
});

test('a guide the player opened is judged against the route\'s own next guide', () => {
	const [out] = core(`
		local _, same = PL.Verdict("guide", { from = "g/a", to = "g/b", expected = "g/b" })
		local c, other = PL.Verdict("guide", { from = "g/a", to = "g/c", expected = "g/b" })
		emit({ same = same, c = c, other = other })`);
	assert.match(out.same, /guide the route goes on with/);
	assert.equal(out.c, 'choice');
	assert.match(out.other, /route's own next guide is g\/b/);
});

// The Scarlet Monastery report of 2026-12-10: a tab the player closed read "you opened guide nil by hand", the dungeon offer's
// own quiet close and reopen read the same, and an open with no guide before was never an entry. Each guide change reaches the
// log as the change log hands it on (GUIDE_CHANGED, then TAB_CLOSED for a close that is not quiet).
test('a guide opened, switched to and closed by hand each read as what they were; a quiet reopen is one open; never "nil"', () => {
	const [out] = core(`
		debugstack = function() return "Interface/AddOns/HopHopQuest/UI/GuideFrameTabs.lua:67: in function <x>" end
		local E = HopHopQuest.Engine
		local shown
		E.GetGuide = function() return shown and { id = shown } or nil end
		local function change(id) shown = id HopHopQuest.Fire("GUIDE_CHANGED", id) end
		change("lookup/pickup/sm")                       -- opened with none open
		change(nil) change("lookup/pickup/sm")           -- HopHopQuest's quiet close and reopen (Lookup/Guide.lua): one open
		change("g/b")                                    -- a tab click: switched
		change(nil) HopHopQuest.Fire("TAB_CLOSED", "g/b") -- the last tab closed by hand
		local list = PL.Entries()
		local kinds, texts = {}, {}
		for i, e in ipairs(list) do kinds[i], texts[i] = e.kind .. ":" .. e.class, e.text end
		emit({ kinds = kinds, texts = texts })`);
	assert.deepEqual(out.kinds, ['guide:choice', 'guide:choice', 'guide:choice', 'close:choice']);
	assert.match(out.texts[0], /^you opened guide lookup\/pickup\/sm by hand, with no guide open before/);
	assert.match(out.texts[1], /^you opened guide lookup\/pickup\/sm by hand/);
	assert.match(out.texts[2], /^you switched from guide lookup\/pickup\/sm to guide g\/b by hand/);
	assert.match(out.texts[3], /^you closed guide g\/b by hand\. No guide is open now/);
	for (const t of out.texts) assert.doesNotMatch(t, /\bnil\b/);
});

test('every verdict names a missing guide or step in words, never "nil"', () => {
	const [out] = core(`
		local texts = {}
		for _, k in ipairs({ { "step", { how = "goto" } }, { "skip", {} }, { "tick", { goal = 1 } }, { "guide", { from = "g/a" } }, { "close", {} } }) do
			local _, t = PL.Verdict(k[1], k[2])
			texts[#texts + 1] = t
		end
		emit({ texts = texts })`);
	for (const t of out.texts) assert.doesNotMatch(t, /\bnil\b/, t);
});

test('the addon\'s own moves are never an entry; the player\'s are, newest last, capped', () => {
	const [out] = core(`
		PL.Note("skip", { step = 3 }, { who = "auto" })
		for i = 1, PL.MAX + 5 do PL.Note("skip", { step = i }, ${CLICK}) end
		local list = PL.Entries()
		emit({ n = #list, first = list[1].text, last = list[#list].text, via = list[1].via })`);
	assert.equal(out.n, 24);
	assert.match(out.first, /guide step 6 by hand/);
	assert.match(out.last, /guide step 29 by hand/);
	assert.equal(out.via, 'UI/GuideFrame.lua:4078');
});

test('a wrapped Engine call keeps its results and notes a move only when the view changed', () => {
	const [out] = core(`
		local view, live = 7, 7
		local E = { GetStepIndex = function() return view end, GetLiveStep = function() return live end,
			Back = function() view = view - 1 return "done", 2 end, Stay = function() return "same" end }
		local facts = function(e, from) local to = e.GetStepIndex() if to == from then return nil end return { from = from, to = to, live = e.GetLiveStep(), how = "back" } end
		PL.Wrap(E, "Back", "step", facts)
		PL.Wrap(E, "Stay", "step", facts)
		debugstack = function() return "Interface/AddOns/HopHopQuest/UI/GuideFrame.lua:4078: in function <x>" end
		local a, b = E.Back()
		local s = E.Stay()
		local list = PL.Entries()
		emit({ a = a, b = b, s = s, n = #list, text = list[1] and list[1].text, who = list[1] and list[1].who })`);
	assert.equal(out.a, 'done');
	assert.equal(out.b, 2);
	assert.equal(out.s, 'same');
	assert.equal(out.n, 1);
	assert.equal(out.who, 'click');
	assert.match(out.text, /pressed Back: guide step 7 to guide step 6, 1 step behind the live step 7/);
});

test('a quest HopHopQuest accepted itself is not a player action; one it did not is, once', () => {
	const [out] = core(`
		HopHopQuest.RoutePlan.Planned = function() return false end -- a route that plans none of them
		PL.Auto(7001)
		stub.fire("QUEST_ACCEPTED", 1, 7001)
		stub.fire("QUEST_ACCEPTED", 2, 5386)
		stub.fire("QUEST_TURNED_IN", 8000, 100)
		stub.fire("QUEST_REMOVED", 8000)
		stub.fire("QUEST_REMOVED", 9000)
		local list = PL.Entries()
		local kinds = {}
		for i, e in ipairs(list) do kinds[i] = e.kind .. ":" .. e.class end
		emit({ kinds = kinds, t = list[1] and list[1].text })`);
	assert.deepEqual(out.kinds, ['accept:off', 'abandon:off']);
	assert.match(out.t, /quest 5386/);
});

test('the summary counts by class and calls out a run of step moves', () => {
	const [out] = core(`
		for i = 1, 4 do PL.Note("step", { from = 7 - i, to = 6 - i, live = 7, how = "back" }, ${CLICK}) end
		PL.Note("accept", { quest = 5386 }, ${CLICK})
		local s = PL.Summary()
		emit({ n = s.n, view = s.byClass.view, off = s.byClass.off, run = s.run })`);
	assert.equal(out.n, 5);
	assert.equal(out.view, 4);
	assert.equal(out.off, 1);
	assert.equal(out.run, 4);
});

test('the report opens with the player block, headed by the plain verdicts', () => {
	const [out] = runAddon({
		stubs: ['stub_ui.lua'],
		addons: [{ name: 'HopHopQuest', files: ['Core/Core.xml', 'Theme/Theme.xml', 'UI/UI.xml'] }],
		script: `uistub.install()
stub.login()
local PL = HopHopQuest.PlayerLog
local RR = HopHopQuest.UI.RoutingReport
-- The first line of the report's first block (title, format line, then "[begin player]").
local function head(lines) return lines[3] == "[begin player]" and lines[4] or lines[3] end
local before = RR.Lines()
for i = 1, 3 do PL.Note("step", { from = 8 - i, to = 7 - i, live = 8, how = "back" }, ${CLICK}) end
PL.Note("accept", { quest = 5386, why = "no guide takes it" }, { who = "click" })
local lines = RR.Lines()
PL.Clear()
emit({ before = head(before), head = head(lines), block = lines, cleared = head(RR.Lines()) })`,
	}).emitted;
	assert.match(out.before, /^Player actions vs plan: none since the game loaded/);
	assert.match(out.head, /^Player actions vs plan: 4 in the last 24 · 3 look only · 1 off the guide/);
	const text = out.block.join('\n');
	assert.match(text, /Churn: 3 Back or Next presses/);
	assert.match(text, /accept · off the guide · quest 5386 entered the log/);
	assert.match(text, /step · look only · you pressed Back/);
	assert.match(out.cleared, /^Player actions vs plan: none/);
});
