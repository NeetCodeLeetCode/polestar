'use strict';
// The accept allow list (Core/AcceptAllow.lua): auto-accept takes the quests a trip to a giver came for (Next stop's
// pick-up stops, "Show me"), at that giver, when the quest passes the shared offer rule (Lookup.OfferBlock).
// The report of 2026-12-04: Next stop sent the player to Nogg for Rig Wars, and auto-accept left it ("no accept
// here after step 25"): a trip's quests were on no list.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

const QUEST = 2841;
const GIVER = 3412;

// o.gives: the trip says what it came for (Nav.StartTrip's sixth argument, after upstream's npc); o.npc: the NPC whose window is open; o.pre: the quest's prerequisite is in the log;
// o.end: the trip ended before the window; o.arrive: a "Show me" trip (it ends on arrival) arrived; o.late: seconds waited after;
// o.skipped: the player skipped the quest by hand; o.full: the quest log is full; o.ask: the quest the window offers; o.leg: the trip is a Next stop leg.
const script = (o) => `
w = stub.world
w.addMap(1454, { name = "Orgrimmar", c = 1, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.moveTo(1454, 50, 50)
w.setLevel(32)
HopHopQuest.RegisterPack({ addon = "HopHopQuest_Test", id = "test", format = 1, title = "Test", author = "Test", version = "1", license = "MIT" })
HopHopQuest.RegisterGuide({ id = "test/lvl", pack = "test", title = "Leveling", category = "Leveling", minLevel = 1, maxLevel = 60,
	steps = { { goals = { { t = "goto", map = 1454, x = 70, y = 70 } } } } })
stub.login()
HopHopQuest.Set("ui.shown", true)
HopHopQuest.Engine.OpenTab("test/lvl", true)
stub.advance(0.6)
local recs = { [${QUEST}] = { id = ${QUEST}, title = "Rig Wars", level = 30, minLevel = 20${o.pre ? ', pre = { 71 }' : ''} } }
HopHopQuest.Codex.Quest = function(id) return recs[id] end
${o.pre ? 'w.onQuest(71, {})' : ''}
w.units.npc = "Creature-0-0-0-0-${o.npc || GIVER}-0000000001"
local N, NSC = HopHopQuest.Nav, HopHopQuest.UI.NextStopCard
local t = N.SetTarget(1454, 51, 50, "Nogg", "e")
${o.leg
	? `NSC.Leg({ npc = ${GIVER}, name = "Nogg", map = 1454, x = 51, y = 50, f = "e", quests = { { id = ${QUEST} } } }, true)`
	: `N.StartTrip(t, "Nogg", "Next stop", "owner"${o.gives ? `, nil, { npc = ${GIVER}, quests = { ${QUEST} } }` : ''})`}
${o.arrive ? `N.StartTrip(t, "Nogg", "Quest giver", nil, nil, { quests = { ${QUEST} } })
HopHopQuest.Fire("NAV_ARRIVED", t)
stub.advance(0.1)` : ''}
${o.late ? `stub.advance(${o.late})` : ''}
${o.end ? 'N.EndTrip()' : ''}
${o.skipped ? `HopHopQuest.CharState().skippedQuests = { [${QUEST}] = true }` : ''}
${o.full ? 'for i = 1, 40 do w.onQuest(9000 + i, {}) end' : ''}
${o.extra || ''}
local E = HopHopQuest.Engine
emit({ offered = HopHopQuest.AcceptAllow.Offered(${QUEST}) or false, wants = E.WantsQuest("accept", ${o.ask || QUEST}), why = E.AcceptRefusal(${o.ask || QUEST}) or false })`;

const run = (o) => runAddon({ stubs: ['stub_world.lua'], addons: ['HopHopQuest'], script: script(o) }).emitted[0];

test('a trip to a giver for a quest: auto-accept takes it there', () => {
	const r = run({ gives: true });
	assert.equal(r.wants, true, JSON.stringify(r));
});

test('a Next stop pick-up leg feeds the allow list with the giver and its quests', () => {
	const r = run({ leg: true });
	assert.equal(r.wants, true, JSON.stringify(r));
});

test('a trip that says nothing about quests leaves the quest, as before', () => {
	const r = run({});
	assert.equal(r.wants, false);
	assert.match(r.why, /no accept here/);
});

test('another giver, another quest, or a trip that ended: left', () => {
	assert.equal(run({ gives: true, npc: 9999 }).wants, false);
	assert.equal(run({ gives: true, ask: 7 }).wants, false);
	assert.equal(run({ gives: true, end: true }).wants, false);
});

test('a quest that fails the offer rule is left, with the rule named: a prerequisite still in the log', () => {
	const r = run({ gives: true, pre: true });
	assert.equal(r.wants, false, JSON.stringify(r));
	assert.match(r.why, /offer rule says pre/);
});

test('a "Show me" trip ends on arrival, and its quest is still taken at that giver', () => {
	const r = run({ arrive: true });
	assert.equal(r.wants, true, JSON.stringify(r));
});

test('a "Show me" claim ends after a while', () => {
	assert.equal(run({ arrive: true, late: 130 }).wants, false);
});

test('a quest the player skipped by hand, or with no room in the log, is left', () => {
	const a = run({ gives: true, skipped: true });
	assert.equal(a.wants, false, JSON.stringify(a));
	assert.match(a.why, /you skipped it/);
	const b = run({ gives: true, full: true });
	assert.equal(b.wants, false, JSON.stringify(b));
	assert.match(b.why, /quest log is full/);
});

test('a trip that came to another giver does not hide the guide\'s own reason for a different quest', () => {
	const r = run({ gives: true, npc: 9999, ask: 7 });
	assert.equal(r.wants, false);
	assert.doesNotMatch(r.why || '', /another giver/);
});

// The quest Next stop came to a giver for is HopHopQuest's own pick whoever accepts it: with auto-accept off, Shift held or the
// automation paused the player takes it by hand, and the rule that leaves quests no guide plans alone (Core/OffGuide.lua)
// must not then read it as the player's own.
test('a trip\'s quest the player takes by hand is kept as HopHopQuest\'s offer', () => {
	const r = run({ gives: true, extra: `stub.fire("QUEST_ACCEPTED", 1, ${QUEST})` });
	assert.equal(r.offered, 'trip', JSON.stringify(r));
});

test('a quest no trip came for, taken by hand, is not kept as an offer', () => {
	const r = run({ extra: `stub.fire("QUEST_ACCEPTED", 1, ${QUEST})` });
	assert.equal(r.offered, false, JSON.stringify(r));
});

test('a trip\'s quest taken by hand at another giver is not kept as an offer', () => {
	const r = run({ gives: true, npc: GIVER + 1, extra: `stub.fire("QUEST_ACCEPTED", 1, ${QUEST})` });
	assert.equal(r.offered, false, JSON.stringify(r));
});
