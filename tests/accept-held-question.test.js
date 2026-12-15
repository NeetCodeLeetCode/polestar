'use strict';
// Auto-accept at a giver whose accept the open guide's live step lists, while the guide waits for the player's answer to
// a group question (`when group`). The report of 2026-12-15: A Host of Evil (6626, an elite group quest) in Razorfen
// Downs' pick-up guide was left at its giver, and the debug log said "the guide's accept of it is at another giver or
// before this step" (the player log: "not due yet"). Grey and chain were not the cause: the guide window asked, and
// auto-accept waits for the answer (Own.stepHolds, the one rule). The refusal now says so (Engine.AcceptHeld).
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

const QUEST = 6626;
const GIVER = 12866;

// o.group: the accept's step asks the group question; o.answer: the player's answer ("do" | "skip"); o.take: the quest
// is taken by hand after the refusal (the step moves on); o.grey: the quest is grey for the character.
const script = (o) => `
w = stub.world
w.addMap(1413, { name = "The Barrens", c = 1, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.moveTo(1413, 49, 95)
w.setLevel(${o.grey ? 42 : 36})
HopHopQuest.RegisterPack({ addon = "HopHopQuest_Test", id = "test", format = 1, title = "Test", author = "Test", version = "1", license = "MIT" })
local ok, err = HopHopQuest.RegisterGuide({ id = "test/pick", pack = "test", title = "Pick up", category = "Lookup", dungeon = "razorfen-downs", minLevel = 1, maxLevel = 60,
	steps = { { goals = { { t = "goto", map = 1413, x = 47.78, y = 90.71 } } },
	  { ${o.group ? `when = { { k = "group", q = ${QUEST} } },` : ''} goals = { { t = "accept", quest = ${QUEST}, npc = ${GIVER}, map = 1413, x = 49, y = 95, title = "A Host of Evil", qlvl = 35 } } },
	  { goals = { { t = "kill", quest = ${QUEST}, target = "Razorfen Thornweaver", npc = 7874, map = 1413, x = 48.47, y = 94.55 } } } } })
assert(ok, err)
HopHopQuest.Guides.Get("test/pick").lookup = { kind = "pickup", id = "razorfen-downs" }
local recs = { [${QUEST}] = { id = ${QUEST}, title = "A Host of Evil", level = 35, minLevel = 28 } }
HopHopQuest.Codex.Quest = function(id) return recs[id] end
stub.login()
HopHopQuest.Set("ui.shown", true)
HopHopQuest.Engine.OpenTab("test/pick", true)
stub.advance(0.6)
HopHopQuest.Engine.Next()
stub.advance(0.6)
w.units.npc = "Creature-0-0-0-0-${GIVER}-0000000001"
local E = HopHopQuest.Engine
${o.answer ? `E.AnswerGroup(${QUEST}, "${o.answer}")\nstub.advance(0.6)` : ''}
local wants = E.WantsQuest("accept", ${QUEST})
local why = E.AcceptRefusal(${QUEST}) or false
local held, heldStep = E.AcceptHeld(${QUEST})
${o.take ? `w.accept(${QUEST}, { { type = "monster", text = "Kill", need = 8 } }, "A Host of Evil")\nstub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)` : ''}
local PL = HopHopQuest.PlayerLog
local facts = PL.AcceptFacts(${QUEST})
local _, verdict = PL.Verdict("accept", facts)
emit({ wants = wants, why = why, held = held or false, heldStep = heldStep or false, afterHeld = (E.AcceptHeld(${QUEST}, 120)) or false, verdict = verdict })`;

const run = (o) => runAddon({ stubs: ['stub_world.lua'], addons: ['HopHopQuest'], script: script(o) }).emitted[0];

test('a pick-up step with no question: auto-accept takes the quest, grey or not', () => {
	for (const grey of [false, true]) {
		const r = run({ grey });
		assert.equal(r.wants, true, JSON.stringify(r));
		assert.equal(r.why, false);
		assert.equal(r.held, false);
	}
});

test('an unanswered group question holds the accept, and the refusal names the question, not another giver', () => {
	const r = run({ group: true, grey: true });
	assert.equal(r.wants, false, JSON.stringify(r));
	assert.equal(r.held, 'group');
	assert.match(r.why, /^held at step 2: the guide waits for your answer to its group question/);
	assert.doesNotMatch(r.why, /another giver/);
});

test('the answer "do" frees the accept; "skip" leaves the quest out', () => {
	assert.equal(run({ group: true, answer: 'do' }).wants, true);
	const skip = run({ group: true, answer: 'skip' });
	assert.equal(skip.wants, false);
	assert.equal(skip.held, false, 'a skipped quest waits for nothing: ' + JSON.stringify(skip));
});

test('a quest taken by hand while the question waits is told as held, not as "not due yet"', () => {
	const r = run({ group: true, take: true });
	assert.equal(r.afterHeld, 'group', JSON.stringify(r));
	assert.match(r.verdict, /waits for your answer to its group question/);
	assert.doesNotMatch(r.verdict, /not due yet/);
});
