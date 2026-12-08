'use strict';
// The one offer rule (Lookup/Sources.lua): PlannerBlock says why a planner may not count or offer a quest, OfferBlock adds the
// log and the prerequisites, OfferBlockOf reads it by record (strict for a quest HopHopQuest offers on its own). Every reader of
// "may HopHopQuest offer quest q" goes through it, so a hand skip, which the accept gate refuses at the giver, is also never planned.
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
		addons: ['HopHopQuest'],
		script: `
stub.stub_ok = true
stub.world.setLevel(32)
stub.login()
local recs = { [${QUEST}] = { id = ${QUEST}, title = "Rig Wars", level = 30, minLevel = 20 } }
HopHopQuest.Codex.Quest = function(id) return recs[id] end
local Lk, AA, E = HopHopQuest.Lookup, HopHopQuest.AcceptAllow, HopHopQuest.Engine
local p = Lk.PlayerInfo()
${extra}`,
	}).emitted[0];
}

test('a quest the player skipped by hand is blocked for every planner and offer reader', () => {
	const r = run(`
		local before = tostring(Lk.PlannerBlock(recs[${QUEST}], p)) .. tostring(Lk.OfferBlock(recs[${QUEST}], p)) .. tostring(Lk.OfferBlockOf(${QUEST})) .. tostring(AA.OfferWhy(${QUEST}))
		HopHopQuest.CharState().skippedQuests = { [${QUEST}] = true }
		emit({ before = before, planner = Lk.PlannerBlock(recs[${QUEST}], p), offer = Lk.OfferBlock(recs[${QUEST}], p),
			byRecord = Lk.OfferBlockOf(${QUEST}), accept = AA.OfferWhy(${QUEST}) })`);
	assert.equal(r.before, 'nilnilnilnil', 'a quest nobody skipped is open');
	assert.equal(r.planner, 'skipped');
	assert.equal(r.offer, 'skipped');
	assert.equal(r.byRecord, 'skipped');
	assert.equal(r.accept, 'skipped');
});

test('with no Codex record the guide\'s own word stands, and a quest HopHopQuest offers itself is blocked: one reader, one argument', () => {
	const r = run(`emit({ guide = Lk.OfferBlockOf(999) or false, strict = Lk.OfferBlockOf(999, true), accept = AA.OfferWhy(999) })`);
	assert.equal(r.guide, false);
	assert.equal(r.strict, 'no Codex record');
	assert.equal(r.accept, r.strict, 'AcceptAllow.OfferWhy is the strict read, not a second rule');
});

test('no reader of the offer rule keeps its own copy of the record lookup or the prerequisite walk', () => {
	const read = (f) => fs.readFileSync(path.join(ROOT, 'addon', f), 'utf8');
	// the accept allow list asks the rule by id; it does not look the record up itself
	assert.doesNotMatch(read('HopHopQuest/Core/AcceptAllow.lua'), /Codex\.Quest|C\.Quest\(/);
	// Free mode keeps no fallback copy of the offer rule: it asks Lookup.OfferBlock
	assert.doesNotMatch(read('HopHopQuest_FreeMode/Free.lua'), /PlannerBlock or Lookup\.QuestBlock/);
});

// A dungeon's own quest is no field work (the friend's report of 2026-12-05: Next stop sent a level 13 Hunter into Undercity to
// Varimathras for The Power to Destroy..., a Ragefire Chasm quest worth 25.9% of a level, counted as 240 s of work). One rule,
// Lookup.FieldBlock, answers for the planners that count a quest as work in the world; OfferBlock stays open for the dungeon
// pick-ups, which offer these quests on purpose.
test('a dungeon\'s own quest is shut to the planners of field work, one that only leads to a dungeon is not', () => {
	const r = run(`
		recs[5725] = { id = 5725, title = "The Power to Destroy...", level = 16, minLevel = 9 }
		recs[5726] = { id = 5726, title = "Lead in", level = 12, minLevel = 9 }
		recs[5727] = { id = 5727, title = "Breadcrumb", level = 12, minLevel = 9 }
		local marks = { [5725] = { key = "rfc" }, [5726] = { key = "rfc", quest = 5725 }, [5727] = { key = "rfc", quest = 5725, breadcrumb = true } }
		local before = tostring(Lk.FieldBlock(recs[5725], p))
		HopHopQuest.Dungeons.QuestMark = function(id) return marks[id] end
		emit({ before = before, own = Lk.FieldBlock(recs[5725], p), offer = Lk.OfferBlock(recs[5725], p) or false,
			lead = Lk.FieldBlock(recs[5726], p) or false, crumb = Lk.FieldBlock(recs[5727], p) or false,
			plain = Lk.FieldBlock(recs[${QUEST}], p) or false, key = Lk.DungeonOwn(5725), none = Lk.DungeonOwn(${QUEST}) or false })`);
	assert.equal(r.before, 'nil', 'with no dungeon mark the quest is open');
	assert.equal(r.own, 'dungeon');
	assert.equal(r.offer, false, 'the dungeon pick-ups still offer it: OfferBlock does not read the mark');
	assert.equal(r.lead, false);
	assert.equal(r.crumb, false);
	assert.equal(r.plain, false);
	assert.equal(r.key, 'rfc');
	assert.equal(r.none, false);
});

test('every reader of the offer rule is on one list, and every scanner that counts Codex quests as field work asks Lookup.FieldBlock', () => {
	const read = (f) => fs.readFileSync(path.join(ROOT, 'addon', f), 'utf8');
	for (const f of ['HopHopQuest/Core/NextStopPlaces.lua', 'HopHopQuest_FreeMode/Free.lua']) {
		const src = read(f);
		assert.match(src, /Lookup\.FieldBlock\(q, p\)/, `${f} asks the field work rule`);
		assert.doesNotMatch(src, /Lookup\.OfferBlock\(/, `${f} keeps no second copy of the rule`);
	}
	const lua = (dir, out = []) => {
		for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
			const p = path.join(dir, e.name);
			if (e.isDirectory()) lua(p, out);
			else if (/\.lua$/.test(e.name) && !/Guides?\d*\.lua$/.test(e.name)) out.push(p);
		}
		return out;
	};
	const rel = (p) => path.relative(path.join(ROOT, 'addon'), p).split(path.sep).join('/');
	const files = lua(path.join(ROOT, 'addon'));
	const using = (re) => files.filter((f) => re.test(fs.readFileSync(f, 'utf8').replace(/^\s*--.*$/gm, ''))).map(rel).sort();
	// Who may ask OfferBlock, which leaves a dungeon's own quest open, and why. A new reader that counts quests as work in the
	// world asks Lookup.FieldBlock instead; one that offers a quest on purpose may join this list with its reason.
	assert.deepEqual(using(/\bOfferBlock(?:Of)?\(/).filter((f) => f !== 'HopHopQuest/Lookup/Sources.lua'), [
		'HopHopQuest/Core/AcceptAllow.lua', // the accept allow list: what the arrow was sent for, by id
		'HopHopQuest/Core/Engine.lua', // Own.offerCheck: the dungeon pick-up and later-guide pick-up rows offer these quests on purpose
		'HopHopQuest/Dungeons/Nearby.lua', // While you're here's dungeon pick-ups
	]);
	// Who may ask FieldBlock: the planners that count a Codex quest as work of a hub or zone.
	assert.deepEqual(using(/\bFieldBlock\(/).filter((f) => f !== 'HopHopQuest/Lookup/Sources.lua'), ['HopHopQuest/Core/NextStopPlaces.lua', 'HopHopQuest_FreeMode/Free.lua']);
	// A scan of the whole Codex for quests to send the player to must be on the FieldBlock list.
	const scanners = files.filter((f) => /Each\("quest"/.test(fs.readFileSync(f, 'utf8')) && /OfferBlock|FieldBlock/.test(fs.readFileSync(f, 'utf8'))).map(rel).sort();
	assert.deepEqual(scanners, ['HopHopQuest/Core/NextStopPlaces.lua', 'HopHopQuest_FreeMode/Free.lua']);
});
