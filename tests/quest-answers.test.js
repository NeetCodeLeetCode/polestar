'use strict';
// QoL/Answers.lua picks the answer to a quest's question at its NPC (fork.questAnswers). Each answer there must be
// the quest's own: its NPC is the one the quest's talk objective names in forever-db, and a quest with a mechanics
// record (data/mechanics-public.json) says the same answer in that record's talk step. One answer, two places: this
// test holds them together.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.join(__dirname, '..');
const SOURCE = fs.readFileSync(path.join(ROOT, 'addon/HopHopQuest/QoL/Answers.lua'), 'utf8');
const MECHANICS = require('../data/mechanics-public.json').quests;

// quest -> { npc, answer } from the Lua table Answers.QUESTIONS.
function questions() {
	const block = SOURCE.match(/Answers\.QUESTIONS = \{([\s\S]*?)\n\}/);
	assert.ok(block, 'Answers.QUESTIONS is in QoL/Answers.lua');
	const out = {};
	for (const m of block[1].matchAll(/\[(\d+)\] = \{ npc = (\d+), answer = "([^"]+)" \}/g)) {
		out[m[1]] = { npc: Number(m[2]), answer: m[3] };
	}
	return out;
}

function talkTargets(quest) {
	const lines = fs.readFileSync(path.join(ROOT, 'forever-db/data/quest_objective.jsonl'), 'utf8').split('\n');
	return lines.filter(Boolean).map((l) => JSON.parse(l)).filter((o) => o.quest === quest && o.kind === 'talk').map((o) => o.target);
}

test('Test of Lore is answered with Neltharion at Braug Dimspirit and Ner\'zhul at Parqual Fintallas', () => {
	assert.deepEqual(questions(), {
		6627: { npc: 4489, answer: 'Neltharion' },
		6628: { npc: 4488, answer: "Ner'zhul" },
	});
});

test("each answered question is at the NPC its quest's talk objective names", () => {
	for (const [quest, rec] of Object.entries(questions())) {
		assert.deepEqual(talkTargets(Number(quest)), [rec.npc], `quest ${quest}`);
	}
});

test("a quest with a mechanics record names the same answer in its talk step (#3028)", () => {
	let checked = 0;
	for (const [quest, rec] of Object.entries(questions())) {
		const steps = MECHANICS[quest]?.steps;
		if (!steps) continue;
		const talk = steps.find((s) => s.action === 'talk' && s.target?.type === 'npc' && s.target.id === rec.npc);
		assert.ok(talk, `quest ${quest} has a talk step at npc ${rec.npc}`);
		assert.ok(talk.fact.includes(rec.answer), `quest ${quest}: "${talk.fact}" names ${rec.answer}`);
		checked++;
	}
	assert.ok(checked >= 1, 'at least one answer is held to a mechanics record');
});
