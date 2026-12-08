'use strict';
// The quest log's route icons (docs/QUEST-PATH.md): QuestPath.State reads the route's own answers, the titles in the
// log and the tracker show the icon and the word, and the older guide mark and "kept for" text step back.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

// A route A -> B with hand-ins: 70 in A (the live step is the first, 70 is at step 2), 80 in B (later). Log quests
// that no guide hands in: 90 (plain), 91 (grey), 92 (a dungeon's own quest), 94 (an accept still ahead needs it
// first). 93 is handed in at a `when dungeon` step of A.
function run(extra = '', inspect = '', stubs = ['stub_world.lua']) {
	return runAddon({
		stubs, addons: ['HopHopQuest'],
		script: `
local w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.moveTo(1429, 48, 42)
w.setLevel(19)
HopHopQuest.RegisterPack({ addon = "HopHopQuest_Test", id = "test", format = 1, title = "Test", author = "Test", version = "1", license = "MIT" })
HopHopQuest.Set("behavior.suggestFrom", "test")
HopHopQuest.RegisterGuide({ id = "test/a", pack = "test", title = "Alpha", category = "Leveling", minLevel = 1, maxLevel = 20, next = "test/b",
	steps = {
		{ goals = { { t = "note", text = "Here" } } },
		{ goals = { { t = "turnin", quest = 70, title = "Ahead" } } },
		{ when = { { k = "dungeon", map = 36, name = "Deadmines" } }, goals = { { t = "turnin", quest = 93, title = "Dungeon hand-in" } } },
		{ goals = { { t = "accept", quest = 99, title = "Needs 94", pre = { 94 } } } },
	} })
HopHopQuest.RegisterGuide({ id = "test/b", pack = "test", title = "Beta", category = "Leveling", minLevel = 1, maxLevel = 30,
	steps = { { goals = { { t = "turnin", quest = 80, title = "Later" } } } } })
for _, q in ipairs({ 70, 80, 90, 91, 92, 93, 94 }) do
	w.accept(q, { { type = "monster", text = "Kill", need = 1 } }, "Quest " .. q)
end
HopHopQuest.Compat.GetQuestLevel = function(q) return q == 91 and 5 or 19 end
HopHopQuest.Dungeons.QuestMark = function(q) if q == 92 then return { key = "deadmines" } end end
stub.login()
stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)
local E, P, QP = HopHopQuest.Engine, HopHopQuest.RoutePlan, HopHopQuest.QuestPath
E.OpenTab("test/a", true)
stub.advance(0.6)
${extra}
P.Invalidate(); QP.Invalidate()
local function st(q) local s = QP.State(q); return s and (s.state .. ":" .. s.code) or "nil" end
local result = { s70 = st(70), s80 = st(80), s90 = st(90), s91 = st(91), s92 = st(92), s93 = st(93), s94 = st(94) }
${inspect}
emit(result)`,
	}).emitted[0];
}

test('each quest reads on route, later, dungeon, off route or skip from the route', () => {
	const out = run();
	assert.match(out.s70, /^on:(now|future)$/);
	assert.equal(out.s80, 'later:later');
	assert.equal(out.s90, 'off:unplanned');
	assert.equal(out.s91, 'skip:grey', 'grey for the character, and no guide hands it in');
	assert.equal(out.s92, 'dungeon:mark', "a dungeon's own quest is not off route");
	assert.equal(out.s93, 'dungeon:held', 'a hand-in at a `when dungeon` step the route holds back');
	assert.equal(out.s94, 'on:opens', 'a later accept needs it first');
});

test('the number of the step that hands the quest in is told in the hover', () => {
	const out = run('', 'result.hover = QP.Hover(QP.State(70), 70)')
	assert.ok(out.hover.length >= 3, JSON.stringify(out.hover));
	assert.match(out.hover[0], /on route/);
	assert.match(out.hover[1], /^On your route\./);
	for (const word of ['on route', 'later', 'dungeon', 'off route', 'skip']) {
		assert.ok(out.hover[out.hover.length - 1].includes(word), `the legend names ${word}`);
	}
});

test('a poor quest the route leaves is skip: its reason is the Quest Room’s own words', () => {
	const out = run(`P.Worth = function(q) if q == 90 then return "low", "Low XP for the walk" end end`,
		'result.hover = QP.Hover(QP.State(90), 90)');
	assert.equal(out.s90, 'skip:low');
	assert.match(out.hover[1], /^Not worth it: Low XP for the walk\./);
});

test('a worthwhile quest the route leaves is off route and says what it pays', () => {
	const out = run(`P.Worth = function(q) if q == 90 then return "good", "Good XP: worth keeping", 1200 end end
HopHopQuest.Levels.LEVEL_XP = HopHopQuest.Levels.LEVEL_XP or {}
HopHopQuest.Levels.LEVEL_XP[19] = 10000`, 'result.hover = QP.Hover(QP.State(90), 90); result.pct = QP.State(90).pct');
	assert.equal(out.s90, 'off:unplanned');
	assert.equal(out.pct, 12);
	assert.match(out.hover[1], /It pays 12% of a level/);
});

test('the dungeon hand-in is on route once the dungeon route is on and the player runs the dungeon', () => {
	const out = run('HopHopQuest.dungeonRoute = true; HopHopQuest.CharState().dungeons[36] = true');
	assert.match(out.s93, /^on:/);
	const skipped = run('HopHopQuest.dungeonRoute = true; HopHopQuest.CharState().dungeons[36] = false');
	assert.equal(skipped.s93, 'dungeon:held');
});

test('the Quest Room list and the icons agree: its quests are the off route, skip and dungeon ones', () => {
	const out = run('', `
local listed = {}
for _, u in ipairs(P.Unneeded() or {}) do listed[#listed + 1] = u.quest end
table.sort(listed)
result.listed = listed
local left = {}
for _, q in ipairs({ 70, 80, 90, 91, 92, 93, 94 }) do
	local s = QP.State(q)
	if s and (s.state == "off" or s.state == "skip") then left[#left + 1] = q end
end
result.left = left`);
	for (const q of out.left) assert.ok(out.listed.includes(q), `${q} is off route or skip, so the Quest Room offers it`);
	for (const q of out.listed) assert.ok([90, 91, 92].includes(q), `${q} is one the Quest Room may offer`);
});

test('a route that cannot say shows nothing, and the switch turns the icons off', () => {
	const out = run('', `
HopHopQuest.Set("fork.questPath", false)
result.off = QP.Owns(70)
HopHopQuest.Set("fork.questPath", true)
result.on = QP.Owns(70)
P.GetTurnIn = function() return { status = "choice" } end
QP.Invalidate()
result.unknown = QP.State(70) == nil
result.ownsUnknown = QP.Owns(70)`);
	assert.equal(out.off, false);
	assert.equal(out.on, true);
	assert.equal(out.unknown, true);
	assert.equal(out.ownsUnknown, false);
});

test('a reroute only ever gives off route; skip depends on the quest alone', () => {
	const out = run('', `
-- Guide C is unrelated; Alpha stays open in its tab, so 70 reads later, not skip.
HopHopQuest.RegisterGuide({ id = "test/c", pack = "test", title = "Gamma", category = "Leveling", minLevel = 1, maxLevel = 20,
	steps = { { goals = { { t = "note", text = "Elsewhere" } } } } })
E.OpenTab("test/c", true)
stub.advance(0.6)
P.Invalidate(); QP.Invalidate()
result.after70 = st(70)
result.after90 = st(90)
result.after91 = st(91)`);
	assert.notEqual(out.after70.split(':')[0], 'skip');
	assert.equal(out.after90, 'off:unplanned');
	assert.equal(out.after91, 'skip:grey');
});

test('the log and the tracker title show the icon and the word; the older marks step back', () => {
	const out = run(`
local ql = stub.questlog
ql.logWidth = 4000
ql.quests[70] = { title = "Ahead", level = 19 }
ql.quests[91] = { title = "Rats", level = 5 }
ql.log = { 70, 91 }`, `
local ql = stub.questlog
ql.updateLog()
result.log70, result.log91 = ql.logText(70), ql.logText(91)
result.hover = ql.hoverLog(70)
result.bookOwned = HopHopQuest.QuestGuides.MarkFor(70, true) == nil
result.bookGossip = HopHopQuest.QuestGuides.MarkFor(70, false) ~= nil or HopHopQuest.QuestGuides.For(70) == nil
HopHopQuest.Set("fork.questPath", false)
ql.updateLog()
result.offLog = ql.logText(91)`, ['stub_world.lua', 'stub_questlog.lua']);
	assert.match(out.log70, /Ahead .*check.*on route/, out.log70);
	assert.match(out.log91, /skip\|r$/, out.log91);
	assert.equal(out.offLog, '[5] Rats', 'the switch off takes the icon away on the next draw');
	assert.equal(out.bookOwned, true, 'the guide mark steps back where the icon speaks');
	assert.ok(out.hover.some((l) => /on route/.test(l)), JSON.stringify(out.hover));
	assert.ok(out.hover.some((l) => /On your route/.test(l)));
});

test('a title with no room for the word keeps the title as it was and never gains a line', () => {
	const out = run(`
local ql = stub.questlog
ql.logWidth = 40
ql.quests[70] = { title = "Ahead", level = 19 }
ql.log = { 70 }`, `
stub.questlog.updateLog()
result.text = stub.questlog.logText(70)`, ['stub_world.lua', 'stub_questlog.lua']);
	assert.equal(out.text, 'Ahead');
});
