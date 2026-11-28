'use strict';
// The steps of a guide as one race and class plays them, for the guide order tool (tools/guide-order.js): where each
// step stands, which steps are walls (a flight, a hearth, training, a level gate, a timer, a condition) and which
// steps must come before which (a quest's accept before its work and its hand-in; a follow-up after its hand-in).

const { toWorld } = require('../guide-audit/geo');
const { playsRace, playsGoal, chainOf, startsOf } = require('../guide-audit/route');
const { CLASS_FILES } = require('../game/races');
const { raceCanBe } = require('../guide-audit/ids');

const OBJECTIVE = new Set(['kill', 'collect', 'interact', 'complete', 'use', 'talk']);
const WALL = new Set(['fly', 'sethome', 'level', 'train', 'skill', 'buy', 'vendor', 'enter', 'die', 'auction', 'craft', 'learn', 'abandon', 'rep', 'money', 'task', 'getfp']);

const classOk = (only, cls) => !only || !only.classes || only.classes.includes(cls);

// A goal's id as the addon reads it: the quest, else the NPC, else the item (the guard in Core/GuideOrder.lua).
const goalId = (g) => (g.quest != null ? g.quest : g.npc != null ? g.npc : g.item != null ? g.item : '');

// A step's signature: its goal types and ids. The addon checks it before it moves a step, so a regenerated guide
// that no longer matches keeps its written order.
const signature = (step) => step.goals.map((g) => `${g.t}${goalId(g)}`).join(',');

// The guard of a run: a hash of its steps' signatures, as Core/GuideOrder.lua computes it (a polynomial hash mod
// 2^31 - 1, exact in doubles).
function guard(signatures) {
	let h = 7;
	for (const ch of Buffer.from(signatures.join('|'), 'utf8')) h = (h * 31 + ch) % 2147483647;
	return h;
}

// A step every race and class plays and nothing conditions: only such steps move.
const common = (s) => !s.only && !s.when && s.goals.every((g) => !g.only);

function point(ref, goal) {
	if (goal.map == null || goal.x == null || goal.t === 'note' || goal.optional) return null;
	return toWorld(ref, goal.map, goal.x, goal.y);
}

// One raw step as a variant (a race and a class) plays it: { idx (1-based, raw), goals, first, last, wall }.
function describe(ref, step, idx, branch, cls) {
	const goals = step.goals.filter((g) => playsGoal(g, branch) && classOk(g.only, cls));
	const pts = goals.map((g) => point(ref, g)).filter(Boolean);
	const wall = !!step.when || !pts.length || goals.some((g) => WALL.has(g.t) || g.limit);
	return { idx, goals, first: pts[0] || null, last: pts[pts.length - 1] || null, wall };
}

// The steps a variant plays, in written order.
function played(ref, guide, branch, cls) {
	const out = [];
	guide.steps.forEach((s, i) => {
		if (playsRace(s.only, branch) && classOk(s.only, cls)) out.push(describe(ref, s, i + 1, branch, cls));
	});
	return out;
}

// Raw runs of common plain steps: [{ from, to }] (1-based, inclusive).
function runsOf(ref, guide) {
	const runs = [];
	let cur = null;
	guide.steps.forEach((s, i) => {
		const plain = common(s) && !describe(ref, s, i + 1, { race: '', faction: '' }, '').wall;
		if (plain) {
			if (!cur) runs.push(cur = { from: i + 1, to: i + 1 });
			cur.to = i + 1;
		} else cur = null;
	});
	return runs.filter((r) => r.to > r.from);
}

// need[k]: the run steps (indexes 0..n-1 inside the run) that must come before step k.
function precedence(steps) {
	const accept = new Map(), turn = new Map(), work = new Map();
	steps.forEach((st, p) => st.goals.forEach((g) => {
		const q = g.quest;
		if (q == null) return;
		if (g.t === 'accept' && !accept.has(q)) accept.set(q, p);
		if (g.t === 'turnin') turn.set(q, Math.max(turn.has(q) ? turn.get(q) : -1, p));
		if (OBJECTIVE.has(g.t)) (work.get(q) || work.set(q, []).get(q)).push(p);
	}));
	const need = steps.map(() => new Set());
	steps.forEach((st, p) => st.goals.forEach((g) => {
		const q = g.quest;
		if (q != null && g.t !== 'accept' && accept.has(q) && accept.get(q) !== p) need[p].add(accept.get(q));
		if (g.t === 'turnin' && work.has(q)) for (const w of work.get(q)) if (w !== p) need[p].add(w);
		if (g.t === 'accept' && Array.isArray(g.pre)) for (const pq of g.pre) if (turn.has(pq) && turn.get(pq) !== p) need[p].add(turn.get(pq));
	}));
	return need;
}

// Every race and class that plays the guide: [{ branch, cls }].
function variantsOf(guides, id) {
	const out = [];
	for (const branch of startsOf(guides)) {
		if (!chainOf(branch, guides).includes(id)) continue;
		for (const cls of CLASS_FILES) if (raceCanBe(branch.race, [cls])) out.push({ branch, cls });
	}
	return out;
}

module.exports = { OBJECTIVE, WALL, classOk, signature, guard, common, describe, played, runsOf, precedence, variantsOf };
