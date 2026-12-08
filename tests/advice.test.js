'use strict';
// The advisor (addon/HopHopQuest/Core/Advice.lua, fork switch fork.betterWay): one voice for every notice that leaves
// the guide's way. What the guide says, the better way with its next stops, and why for each reason code, in plain
// words. The real Core on the world stub.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

function lines(script) {
	return runAddon({
		stubs: ['stub_world.lua'],
		addons: [{ name: 'HopHopQuest', files: ['Core/Core.xml'] }],
		script: `stub.login()
local A = HopHopQuest.Advice
${script}`,
	}).emitted;
}

test('the guide says, the better way and why, for an on-the-way change', () => {
	const [out] = lines(`emit(A.Lines({ size = "choice", source = "later", guide = "Kill Young Wolf",
	stops = { "Kobold Vermin", "Young Wolf", "Goldshire", "Lion's Pride Inn" }, reason = { code = "detour" }, xp = 350, secs = 40 }))`);
	assert.deepEqual(out, {
		says: 'The guide says: Kill Young Wolf',
		better: 'Better: Kobold Vermin, then Young Wolf, then Goldshire',
		why: 'It costs about 40 s more, for about 350 XP.',
	});
});

test('every reason code has its words, with its numbers', () => {
	const [out] = lines(`local why = {}
local function say(code, r, c) c = c or {}; r = r or {}; r.code = code; c.reason = r; why[code] = A.Why(c) end
say("onway"); say("detour", nil, { secs = 150 }); say("passed"); say("later"); say("log"); say("next")
say("pays", { ratio = 1.84 }); say("nothing"); say("outleveled", { guide = "Elwynn Forest" })
say("chain", { xp = 6620, quests = 7 }); say("order", { saves = 240 })
local missing = {}
for _, code in ipairs(A.CODES) do if not why[code] then missing[#missing + 1] = code end end
emit({ why = why, missing = table.concat(missing, ",") })`);
	assert.equal(out.missing, '', 'every code of A.CODES has its words');
	assert.deepEqual(out.why, {
		onway: 'It is right on your way.',
		detour: 'It costs about 3 min more.',
		passed: 'You passed its step earlier, and it is on your way now.',
		later: 'A later step does it, and it is on your way now.',
		log: 'It is in your quest log, and no step of the guide does it.',
		next: 'The next guide takes it, and it is here now.',
		pays: 'It pays 1.8 times the XP a minute of staying here.',
		nothing: 'Nothing near you pays more for the time.',
		outleveled: 'You have outleveled Elwynn Forest.',
		chain: 'It opens about 6620 XP over 7 more quests.',
		order: 'This order saves about 4 min of walking.',
	});
});

test('an unknown code, a missing number, one stop or no guide stop says nothing for that line', () => {
	const [out] = lines(`emit({
	unknown = A.Why({ reason = { code = "nobody-knows" } }) or false,
	noRatio = A.Why({ reason = { code = "pays" } }) or false,
	oneStop = A.Better({ stops = { "Kobold Vermin" } }) or false,
	noGuide = A.Says({ stops = { "a", "b" } }) or false,
})`);
	assert.deepEqual(out, { unknown: false, noRatio: false, oneStop: false, noGuide: false });
});

test('the log keeps every notice with codes and numbers, ends an open one replaced, takes the first answer, and clears', () => {
	const [out] = lines(`local first = A.Told({ size = "course", source = "nextstop", guide = "Far camp, 6 min away", stops = { "Merrow Fields", "Scout Merrow" },
	reason = { code = "pays", ratio = 2, guide = "Elwynn Forest" }, place = 9002, guideStep = 1, guideGoal = 1 }, true)
stub.advance(2)
local toast = A.Told({ size = "choice", source = "later", reason = { code = "later" }, quest = 7, step = 5, xp = 20, secs = 0 }, false)
stub.advance(1)
local second = A.Told({ size = "course", source = "nextstop", reason = { code = "nothing" }, place = 9003 }, true)
stub.advance(3)
A.Answer("take", nil, second); A.Answer("skip", nil, second)
A.Answer("let go", "went back to the guide", toast)
local log = A.Log()
local function row(d) return { size = d.size, code = d.code, args = d.args or false, said = d.said, place = d.place or false,
	quest = d.quest or false, answer = d.answer or false, why = d.why or false, after = d.answeredAt and (d.answeredAt - d.at) or false } end
local kept = { row(log[1]), row(log[2]), row(log[3]) }
local newest = A.Last() == second
A.ClearLast()
emit({ kept = kept, newest = newest, cleared = #A.Log(), on = A.On() })`);
	assert.deepEqual(out, {
		kept: [
			{ size: 'course', code: 'pays', args: { ratio: 2 }, said: true, place: 9002, quest: false, answer: 'replaced', why: false, after: 3 },
			{ size: 'choice', code: 'later', args: false, said: false, place: false, quest: 7, answer: 'let go', why: 'went back to the guide', after: 4 },
			{ size: 'course', code: 'nothing', args: false, said: true, place: 9003, quest: false, answer: 'take', why: false, after: 3 },
		],
		newest: true,
		cleared: 0,
		on: true,
	});
});
