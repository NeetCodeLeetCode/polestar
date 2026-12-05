'use strict';
// The one offer rule (Lookup/Sources.lua): PlannerBlock says why a planner may not count or offer a quest, OfferBlock adds the
// log and the prerequisites, OfferBlockOf reads it by record (strict for a quest Polestar offers on its own). Every reader of
// "may Polestar offer quest q" goes through it, so a hand skip, which the accept gate refuses at the giver, is also never planned.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { runAddon } = require('./helpers/lua');
const { ROOT } = require('../tools/lib/paths');

const QUEST = 2841;

function run(extra) {
	return runAddon({
		stubs: ['stub_world.lua'],
		addons: ['Polestar'],
		script: `
stub.stub_ok = true
stub.world.setLevel(32)
stub.login()
local recs = { [${QUEST}] = { id = ${QUEST}, title = "Rig Wars", level = 30, minLevel = 20 } }
Polestar.Codex.Quest = function(id) return recs[id] end
local Lk, AA, E = Polestar.Lookup, Polestar.AcceptAllow, Polestar.Engine
local p = Lk.PlayerInfo()
${extra}`,
	}).emitted[0];
}

test('a quest the player skipped by hand is blocked for every planner and offer reader', () => {
	const r = run(`
		local before = tostring(Lk.PlannerBlock(recs[${QUEST}], p)) .. tostring(Lk.OfferBlock(recs[${QUEST}], p)) .. tostring(Lk.OfferBlockOf(${QUEST})) .. tostring(AA.OfferWhy(${QUEST}))
		Polestar.CharState().skippedQuests = { [${QUEST}] = true }
		emit({ before = before, planner = Lk.PlannerBlock(recs[${QUEST}], p), offer = Lk.OfferBlock(recs[${QUEST}], p),
			byRecord = Lk.OfferBlockOf(${QUEST}), accept = AA.OfferWhy(${QUEST}) })`);
	assert.equal(r.before, 'nilnilnilnil', 'a quest nobody skipped is open');
	assert.equal(r.planner, 'skipped');
	assert.equal(r.offer, 'skipped');
	assert.equal(r.byRecord, 'skipped');
	assert.equal(r.accept, 'skipped');
});

test('with no Codex record the guide\'s own word stands, and a quest Polestar offers itself is blocked: one reader, one argument', () => {
	const r = run(`emit({ guide = Lk.OfferBlockOf(999) or false, strict = Lk.OfferBlockOf(999, true), accept = AA.OfferWhy(999) })`);
	assert.equal(r.guide, false);
	assert.equal(r.strict, 'no Codex record');
	assert.equal(r.accept, r.strict, 'AcceptAllow.OfferWhy is the strict read, not a second rule');
});

test('no reader of the offer rule keeps its own copy of the record lookup or the prerequisite walk', () => {
	const read = (f) => fs.readFileSync(path.join(ROOT, 'addon', f), 'utf8');
	// the accept allow list asks the rule by id; it does not look the record up itself
	assert.doesNotMatch(read('Polestar/Core/AcceptAllow.lua'), /Codex\.Quest|C\.Quest\(/);
	// Free mode keeps no fallback copy of the offer rule: it asks Lookup.OfferBlock
	assert.doesNotMatch(read('Polestar_FreeMode/Free.lua'), /PlannerBlock or Lookup\.QuestBlock/);
});
