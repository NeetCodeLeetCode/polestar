'use strict';
// The rules of the scenario tests (tests/lua/scenario_rules.lua) that a pasted routing report can show. A report
// holds the last 16 arrow changes with the reason behind each, so it can show an arrow that flips and a line let go as
// a walk away soon after it was taken, not where the player stood. docs/SCENARIOS.md.
//
//   const { lintReport } = require('./lib/report-rules');
//   lintReport(text) -> [{ rule, at, msg }]     at: the time of day of the change; empty when no rule broke
//
// To add a rule: add a function to RULES. It gets the parsed report and its scorecard and returns a list of { at, msg }.

const fs = require('node:fs');
const path = require('node:path');
const { scoreReport } = require('./report-score');
const { ROOT } = require('./paths');

// Seconds in which an arrow that goes A, B, A counts as flipping, as in the scenario rule no-flip-flop.
const FLIP_SECS = 30;
// Seconds after an objective was taken in which a walk away from it is suspect: the player was still near it.
const QUICK_SECS = 20;

// Seconds after the reorder showed a step in which another mover putting the earlier step back counts as dropping it.
const REORDER_HOLD_SECS = 900;

// Yards from a ride's landing within which the travel planner sees it arrive (Travel.lua's DOCK_ARRIVE).
const DOCK_ARRIVE = 120;

// Seconds a released step may rest while it still saves more than the reorder's own take bar before a report calls it suspect.
const LONG_REST_SECS = 120;

const secsOf = (t) => t.split(':').reduce((a, v) => a * 60 + Number(v), 0);
// A time of day (seconds since midnight) as "hh:mm:ss", as a report writes it.
const clockOf = (s) => [Math.floor(s / 3600) % 24, Math.floor(s / 60) % 60, Math.floor(s) % 60].map((v) => String(v).padStart(2, '0')).join(':');
// The number after `key` in a decision's "numbers:" line, or null.
const numberOf = (d, key) => {
	const m = new RegExp(`(?:^|[ ,])${key} (-?[\\d.]+)`).exec((d.detail || []).join(' '));
	return m ? Number(m[1]) : null;
};

// Seconds after the player's Back in which a trip by itself is suspect. The Back holds until a new level or zone
// (Course.Back), which a report cannot see, so the rule looks at the next half hour only.
const BACK_SECS = 1800;
// Seconds in which a trip that let go of the arrow and came back to the same place counts as a restart.
const RESTART_SECS = 60;

// Seconds in which three refusals of one planner by the same holder count as asking again and again (scenario rule
// no-refusal-storm).
const REFUSAL_SECS = 10;
// Seconds after the arrow took a line in which letting it go for a step change counts as dropping it at once (scenario
// rule no-quick-line-release).
const LINE_SECS = 3;

// The Course's moves in a report's decisions, oldest first: { at, time, who, result, held }. A decision line reads
// "aim aim refused quest 97538: took a line (held by reorder)" or "reorder view released: went back ...".
const movesOf = (r) =>
	((r.course && r.course.decisions) || [])
		.map((d) => {
			const m = /^(\w+) (\w+) (done|refused|released|failed)\b(.*)$/.exec(d.text);
			if (!m) return null;
			const held = /\(held by ([^)]+)\)\s*$/.exec(m[4]);
			return { at: secsOf(d.time), time: d.time, who: m[1], what: m[2], result: m[3], rest: m[4], held: held ? held[1] : null };
		})
		.filter(Boolean)
		.reverse() // the report lists the newest first: within one second too
		.sort((a, b) => a.at - b.at);

// Times what the guide for the level pays that a place in the world must pay to win over it (Bar.LEAVE).
const LEVEL_BAR = 1.5;

// Whether an arrow change is the player's Back: the guide's own goal again, by a click, because a trip ended.
const isBack = (c) => c.who === 'you' && c.kind === 'guide' && /trip ended/.test(c.because || '');

// The prerequisites of each quest, from the repository's public quest data (forever-db/data/quest_prereq.jsonl, the
// table the addon's Codex is built from): quest -> { all: [ids], any: [ids] }. Breadcrumbs never block. Read once.
let prereqs = null;
const prereqsOf = (id) => {
	if (!prereqs) {
		prereqs = new Map();
		const file = path.join(ROOT, 'forever-db', 'data', 'quest_prereq.jsonl');
		for (const line of fs.existsSync(file) ? fs.readFileSync(file, 'utf8').split('\n') : []) {
			if (!line.trim()) continue;
			const r = JSON.parse(line);
			if (r.breadcrumb) continue;
			const e = prereqs.get(r.quest) || { all: [], any: [] };
			(r.mode === 'any' ? e.any : e.all).push(r.pre);
			prereqs.set(r.quest, e);
		}
	}
	return prereqs.get(id) || { all: [], any: [] };
};

// Quests the public quest data files as a dungeon's (forever-db/data/quest.jsonl, type 81): a run inside the dungeon finishes
// them. Read once.
let dungeonQuests = null;
const isDungeonQuest = (id) => {
	if (!dungeonQuests) {
		dungeonQuests = new Set();
		const file = path.join(ROOT, 'forever-db', 'data', 'quest.jsonl');
		for (const line of fs.existsSync(file) ? fs.readFileSync(file, 'utf8').split('\n') : []) {
			if (!line.trim()) continue;
			const r = JSON.parse(line);
			if (r.type === 81) dungeonQuests.add(r.id);
		}
	}
	return dungeonQuests.has(id);
};

// The quests a report shows as an offer to take: the arrow's accept at guide step -5 (Own.DUNGEON_STEP), whose quest comes
// from the Codex, and the "While here: Take ... · quest N" row (a pick-up offered beside the step). A guide's own accept
// is the guide's word, but a quest whose prerequisite is in the log is not given by anyone, so no row may offer it.
const offersOf = (r) => {
	const out = [];
	const m = /\(guide step -5\).*\(accept, quest (\d+)\)/.exec((r.arrow && r.arrow.target) || '');
	if (m) out.push(Number(m[1]));
	for (const l of r.lines || []) {
		const w = /^While here: Take .* · quest (\d+)\b/.exec(l);
		if (w && !out.includes(Number(w[1]))) out.push(Number(w[1]));
	}
	return out;
};

// Where quests start, from the repository's public quest data (forever-db/data/quest_start.jsonl, npc.jsonl): npc id ->
// { name, quests: Set }. Read once.
let givers = null;
const giversOf = () => {
	if (!givers) {
		givers = new Map();
		const read = (file, each) => {
			const f = path.join(ROOT, 'forever-db', 'data', file);
			for (const line of fs.existsSync(f) ? fs.readFileSync(f, 'utf8').split('\n') : []) if (line.trim()) each(JSON.parse(line));
		};
		const at = (id) => givers.get(id) || givers.set(id, { name: null, quests: new Set() }).get(id);
		read('quest_start.jsonl', (r) => { if (r.kind === 'npc') at(r.id).quests.add(r.quest); });
		read('npc.jsonl', (r) => { if (givers.has(r.id)) givers.get(r.id).name = r.name; });
	}
	return givers;
};

// The quest ids the guides of one faction name anywhere (guides/forever, the other faction's folder left out), as a Set. A
// quest in none of them is on no guide of the route. Comments are left out. A quest id follows accept, turnin, complete or abandon, or `quest` on a work line (other numbers are items and creatures).
const guideQuests = {};
const guideQuestsOf = (faction) => {
	const key = String(faction || '').toLowerCase();
	if (!guideQuests[key]) {
		const ids = new Set();
		const other = key === 'horde' ? 'alliance' : key === 'alliance' ? 'horde' : null;
		const walk = (dir) => {
			for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
				const f = path.join(dir, e.name);
				if (e.isDirectory()) {
					if (!(dir === path.join(ROOT, 'guides', 'forever') && e.name === other)) walk(f);
				} else if (e.name.endsWith('.guide')) {
					for (const line of fs.readFileSync(f, 'utf8').split('\n')) {
						for (const m of line.replace(/(--|#).*$/, '').matchAll(/\b(?:(?:accept|turnin|complete|abandon)|quest)\s+(\d+)/g)) ids.add(Number(m[1]));
					}
				}
			}
		};
		walk(path.join(ROOT, 'guides', 'forever'));
		guideQuests[key] = ids;
	}
	return guideQuests[key];
};

const RULES = {
	// A report names every guide and step in words: a change to or from none reads "no guide" or "no step" (GuideLog.GuideName,
	// GuideLog.StepName). The Scarlet Monastery report of 2026-12-10 read "you opened guide nil by hand" for a tab the player
	// closed, and "because the guide moved to step nil" for a step that went to none.
	'report-says-no-nil': (r, _card, text) => {
		const out = [];
		for (const l of String(text || '').split('\n')) {
			if (!/\b(guide|step) nil\b/.test(l)) continue;
			const t = /^\s*(\d\d:\d\d:\d\d)/.exec(l);
			out.push({ at: t ? t[1] : null, msg: `a line names a guide or a step as "nil": ${l.trim().slice(0, 120)}` });
		}
		return out;
	},

	// An On the way row of a kind the arrow takes by itself (work, turnin, take: Own.AIM_KINDS) that the route weighed (now,
	// later, off) cannot be left out as "a kind it does not take": the arrow's poll weighed no line, and the row must say that
	// poll's reason. The Scarlet Monastery report of 2026-12-10 (a hand-in, Autopilot with a dungeon pick-up guide open) and the
	// Gnomeregan report of 2026-12-05 (a work row, a hand-in guide open).
	'row-reason-fits-its-kind': (r, _card, text) => {
		const out = [];
		for (const l of String(text || '').split('\n')) {
			const m = /^\s+quest (\d+) \((work|turnin|take)\) · .*· (on the way now|on a later leg|off the route)\b.*a kind it does not take/.exec(l);
			if (m) out.push({ at: null, msg: `the On the way row of quest ${m[1]} (${m[2]}) says "a kind it does not take", and the arrow takes ${m[2]} lines` });
		}
		return out;
	},

	// The first frame after the load spans the loading screen: a slowest frame of a second or more at 0.0 s with no "loading
	// screen frame" note is the load counted as a stutter (the Scarlet Monastery report of 2026-12-10: "slowest 7.3 s at 0.0 s").
	'login-frame-not-the-load': (r, _card, text) => {
		const m = /first \d+ s in the world: \d+ frames, slowest ([\d.]+) s at 0\.0 s\b(.*)$/m.exec(String(text || ''));
		if (!m || /loading screen frame/.test(m[2])) return [];
		return [{ at: null, msg: `the first frame in the world (${m[1]} s, the loading screen) is counted as the slowest frame of play` }];
	},

	// With Autopilot on, the arrow takes no line for the work of a quest that no guide of the route plans: a quest the
	// player took by hand is the player's own (the report of 2026-12-05: Desolace, Collect Bloodbelly Fish for quest 5386,
	// on no guide). The offline reading is the strict one: a quest named by no guide of the faction at all, whatever the route
	// (scenario rule off-guide-pick-ignored; the shared rule is Core/OffGuide.lua). A line the arrow took (step -4, the
	// quest log's own work lines) carries its quest in its goal number: quest * 100 + the objective line.
	'autopilot-ignores-unplanned-picks': (r) => {
		if (!(r.lines || []).some((l) => /^Autopilot: on\b/.test(l)) || !r.who) return [];
		const known = guideQuestsOf(r.who.faction);
		const out = [];
		for (const c of (r.changes && r.changes.arrow) || []) {
			if (c.kind !== 'objective' || c.guideStep !== -4) continue;
			const m = /\(guide step -4\) goal (\d+)/.exec(c.text);
			if (!m) continue;
			const quest = Math.floor(Number(m[1]) / 100);
			if (!known.has(quest)) out.push({ at: c.time, msg: `the arrow took work of quest ${quest} with Autopilot on, and no guide names that quest` });
		}
		return out;
	},

	// With Autopilot on, every report says what the hand-picked-quest rule did ("Autopilot ignores: ids", or "not applied" and
	// why). A build that leaves the line out while a quest taken by hand off the guide has an On the way row did not apply
	// the rule: the user's report of 2026-12-05 (the Gnomeregan hand-in guide open, quest 535 from Tarren Mill; the rule
	// then judged only a level-range guide open). Skipped when the player chose to include such quests.
	'autopilot-says-what-it-ignores': (r) => {
		const lines = (r.lines || []).map((l) => l.trim());
		if (!lines.some((l) => /^Autopilot: on\b/.test(l))) return [];
		if (lines.some((l) => /^Autopilot ignores:/.test(l) || /behavior\.handPicked=on/.test(l))) return [];
		const picked = new Set();
		for (const l of lines) {
			const m = /· accept · off the guide · quest (\d+) entered the log/.exec(l);
			if (m) picked.add(Number(m[1]));
		}
		const out = [];
		for (const l of lines) {
			const m = /^quest (\d+) \(work\) · .*on the way/.exec(l);
			if (m && picked.has(Number(m[1]))) out.push({ at: null, msg: `an On the way row for quest ${m[1]}, taken by hand and off the guide, with Autopilot on and no "Autopilot ignores" line: the rule did not run` });
		}
		return out;
	},

	// A quest the player is killing for (a progress line in the quest timeline) and still holds open is named by the report:
	// a Shared work row or an On the way row. The user's report of 2026-12-05 (Stranglethorn, Lashtail Raptors for quest
	// 568, three kills made) listed neither: the row limit cut it and the level rule held its line back. Reports of a build
	// before the Shared work part are skipped. docs/SCENARIOS.md.
	'started-work-is-named': (r) => {
		const lines = (r.lines || []).map((l) => l.trim());
		if (!lines.some((l) => /^Shared work:/.test(l))) return [];
		const log = lines.find((l) => /^Quest log \d+\/\d+:/.test(l)) || '';
		const open = new Set([...log.matchAll(/(?:^|[ :,])(\d+) \d+\/\d+/g)].map((m) => Number(m[1])));
		const named = new Set();
		for (const l of lines) {
			const m = /^quest (\d+) (?:objective \d+|\(work\))/.exec(l);
			if (m) named.add(Number(m[1]));
		}
		const out = [];
		const seen = new Set();
		for (const l of lines) {
			const m = /^(\d\d:\d\d:\d\d) .*· progress · quest (\d+) ·/.exec(l);
			if (!m || seen.has(m[2]) || !open.has(Number(m[2])) || named.has(Number(m[2]))) continue;
			seen.add(m[2]);
			out.push({ at: m[1], msg: `quest ${m[2]} shows kill or item progress and is still open, and no Shared work or On the way row names it` });
		}
		return out;
	},

	// Auto-accept left a quest at the giver a Next stop trip had just led the arrow to: "no accept here". A trip to a
	// giver comes for that giver's quests, so auto-accept takes them (the report of 2026-12-04: Next stop led to Nogg
	// for Rig Wars and the window was left five times). The shared accept allow list, Core/AcceptAllow.lua.
	'auto-accept-takes-trip-quest': (r) => {
		const arrow = (r.changes && r.changes.arrow) || [];
		const out = [];
		for (const l of r.log || []) {
			const m = /^auto-accept left (\d+) \(\w+ (\d+)\): no accept here/.exec(l.text);
			if (!m) continue;
			const at = secsOf(l.time);
			const giver = giversOf().get(Number(m[2]));
			if (!(giver && giver.name && giver.quests.has(Number(m[1])))) continue;
			let now = null;
			for (const c of arrow) if (c.clock <= at) now = c;
			if (now && now.kind === 'trip' && now.what === `a trip: Next stop to ${giver.name}`) {
				out.push({ at: l.time, msg: `auto-accept left quest ${m[1]} at ${giver.name} (npc ${m[2]}) while the Next stop trip led the arrow there: "no accept here"` });
			}
		}
		return out;
	},

	// Auto-accept left a quest whose accept the live step lists, and blamed "another giver or before this step". The
	// guide window asks a group question the player has not answered, and auto-accept waits for it (Own.stepHolds): a
	// build that knows says "held at step N" (the report of 2026-12-15: A Host of Evil in Razorfen Downs' pick-up guide).
	// The player log names the step the guide lists the accept at, so a refusal "after step N" for the same N is wrong.
	'auto-accept-names-held-question': (r) => {
		const listed = new Map();
		for (const l of r.lines || []) {
			const m = /quest (\d+) entered the log and .*lists it at guide step (\d+)/.exec(l);
			if (m) listed.set(Number(m[1]), Number(m[2]));
		}
		const seen = new Set();
		const out = [];
		for (const l of r.log || []) {
			const m = /^auto-accept left (\d+) \(\w+ \d+\): no accept here after step (\d+) \(the guide's accept of it is at another giver or before this step\)/.exec(l.text);
			if (!m || seen.has(m[1]) || listed.get(Number(m[1])) !== Number(m[2])) continue;
			seen.add(m[1]);
			out.push({ at: l.time, msg: `auto-accept left quest ${m[1]} blaming "another giver or before this step", while the live step ${m[2]} lists its accept: the guide waits for the player's answer to a question (Own.stepHolds)` });
		}
		return out;
	},

	// A quest offered to take while a prerequisite of it is still in the log, not handed in: the user's report of
	// 2026-12-04, Hearts of Zeal offered at Master Apothecary Faranell with Going, Going, Guano! in the log. The game gives
	// a follow-up only after the hand-in (scenario rule no-offer-before-prerequisite).
	'no-offer-before-prerequisite': (r) => {
		const log = new Set(((r.questLog && r.questLog.entries) || []).filter((e) => !e.done).map((e) => e.id));
		const finished = new Set((r.finishedQuests && r.finishedQuests.ids) || []);
		const at = r.reportAt != null ? clockOf(r.reportAt) : null;
		const out = [];
		// A newer build writes the facts behind each pick-up ("Offer facts, quest N: ... the rule: shut, pre · a dungeon pick-up"):
		// one that its own rule shuts is offered anyway.
		for (const l of r.lines || []) {
			const m = /^Offer facts, quest (\d+):.*the rule: shut, (\w+).* · (a dungeon pick-up|a later guide's pick-up)$/.exec(l);
			if (m) out.push({ at, msg: `quest ${m[1]} is offered as ${m[3]} while the offer rule shuts it (${m[2]})` });
		}
		for (const q of offersOf(r)) {
			const pre = prereqsOf(q);
			const heldAll = pre.all.filter((id) => !finished.has(id) && log.has(id));
			const heldAny = pre.any.length && !pre.any.some((id) => finished.has(id)) ? pre.any.filter((id) => log.has(id)) : [];
			const held = [...heldAll, ...heldAny];
			if (held.length) out.push({ at, msg: `quest ${q} is offered to take while its prerequisite ${held.join(', ')} is in the log, not handed in` });
		}
		return out;
	},

	// The arrow flipped on its own within a short time. A flip the player made (a click) is theirs.
	'no-flip-flop': (r, card) =>
		card.arrow.flipList
			.filter((f) => f.seconds <= FLIP_SECS && f.by === 'addon')
			.map((f) => ({ at: f.at, msg: `the arrow went back to its first place after ${f.seconds} s, with no click (it went to ${f.via} in between)` })),

	// The step reorder handed its shown step back as a walk away and then kept it out for minutes while the step still saved
	// more than the bar to show a step: the walk away was measured to one point of the step, not to where its goals are
	// worked (the camp's far side, a second goal of the step). Suspect, as the report cannot show where the player stood.
	'no-long-reorder-rest': (r) => {
		const decisions = (r.course && r.course.decisions) || [];
		const out = [];
		for (const rel of decisions) {
			if (rel.who !== 'reorder' || !/released/.test(rel.text) || !/walked away from the shown step/.test(rel.text)) continue;
			const from = secsOf(rel.time);
			let last = null;
			for (const d of decisions) {
				const at = secsOf(d.time);
				const saved = numberOf(d, 'saved');
				const take = numberOf(d, 'take');
				if (d.who === 'reorder' && at > from && /walked away from the step that walks least|resting after a hand-back/.test(d.reason || d.text) && saved !== null && take !== null && saved >= take) {
					if (!last || at > secsOf(last.time)) last = d;
				}
			}
			if (last && secsOf(last.time) - from >= LONG_REST_SECS) {
				out.push({ at: rel.time, msg: `the reorder handed back its step as a walk away and kept it out for ${secsOf(last.time) - from} s while it still saved ${numberOf(last, 'saved')} s (the bar is ${numberOf(last, 'take')} s)` });
			}
		}
		return out;
	},

	// The player went back from a step to the live step by hand while the reorder showed it, and the reorder rests it. The
	// arrow never starts a path to a stop the reorder owns, so a line of that step the report names "the guide's own next stop,
	// which the step reorder owns" has nobody to lead it (scenario rule reorder-owns-only-what-it-shows). The report of
	// 2026-12-08, Desolace: the satyrs, quest 97265, guide step 34, the arrow back at the demon mine 859 yd away.
	'reorder-owns-only-what-it-shows': (r, card, text) => {
		const lines = String(text || '').split('\n');
		const rested = new Set();
		for (const l of lines) {
			if (!l.startsWith('Course rest:')) continue;
			for (const m of l.matchAll(/reorder:[^,\s]*?:(\d+)(?::hand)?(?=,|$)/g)) rested.add(Number(m[1]));
		}
		const wentBack = new Set();
		for (const l of lines) {
			const m = /you picked a step: guide step (\d+) to guide step \d+, the live step/.exec(l);
			if (m) wentBack.add(Number(m[1]));
		}
		const stepOf = new Map();
		for (const m of lines.join('\n').matchAll(/guide step (\d+)\) goal \d+ \([a-z]+, quest (\d+)\)/g)) stepOf.set(Number(m[2]), Number(m[1]));
		for (const m of lines.join('\n').matchAll(/Course head: .*?step (\d+), quest (\d+)/g)) stepOf.set(Number(m[2]), Number(m[1]));
		const out = [];
		for (const l of lines) {
			const m = /^Objective \d+: quest (\d+) .*lost: the guide's own next stop, which the step reorder owns/.exec(l);
			const s = m && stepOf.get(Number(m[1]));
			if (s && rested.has(s) && wentBack.has(s)) {
				out.push({ at: r.reportAt != null ? clockOf(r.reportAt) : null, msg: `quest ${m[1]} was held back as the reorder's own while the reorder rests guide step ${s}, which the player went back from by hand` });
			}
		}
		return out;
	},

	// The player pressed Back to the guide, and a trip by itself started anyway (scenario rule back-holds). The user's
	// report of 2026-12-02: a Back at 20:28:22, then Next stop to the Festival Talespinner at 20:28:42.
	// Above the open guide's top level, Next stop weighs the guide for the level first: a place in the world wins only
	// when it pays LEVEL_BAR times that guide (NS.LEVEL). A report whose ranking has no row for that guide never
	// weighed it (a build before it did, or no guide for the level had work left).
	'level-guide-first': (r) => {
		const above = r.course.above;
		const w = r.nextStop.weighed;
		if (!above || !w) return [];
		const chosen = w.places.find((p) => p.outcome === 'chosen');
		if (!chosen || chosen.type === 'guide') return [];
		const guide = w.places.find((p) => p.type === 'guide');
		const at = r.reportAt != null ? clockOf(r.reportAt) : null;
		if (!guide) return [{ at, msg: `level ${above.level} is past the open guide's ${above.lo} to ${above.top}, and Next stop chose ${chosen.name} without weighing the guide for the level` }];
		if (chosen.rate < guide.rate * LEVEL_BAR) return [{ at, msg: `Next stop chose ${chosen.name} at ${chosen.rate}% a minute, under ${LEVEL_BAR} times the ${guide.rate}% of the guide for the level` }];
		return [];
	},

	// Next stop counted a dungeon's quest as work of a hub or zone, at a flat 240 s: the friend's report of 2026-12-05 sent a level 13
	// Hunter to Varimathras in Undercity for The Power to Destroy..., a Ragefire Chasm quest (scenario rule
	// no-dungeon-quest-as-field-work). Reads the quest ids a newer build writes on each row.
	'no-dungeon-quest-as-field-work': (r) => {
		const w = r.nextStop.weighed;
		if (!w) return [];
		const at = r.reportAt != null ? clockOf(r.reportAt) : null;
		const out = [];
		for (const p of w.places) {
			if (p.type !== 'hub' && p.type !== 'zone') continue;
			const own = (p.questIds || []).filter(isDungeonQuest);
			if (own.length) out.push({ at, msg: `${p.name} (${p.type}) counts a dungeon's quest as field work: ${own.join(', ')}` });
		}
		return out;
	},

	'back-holds': (r) => {
		const out = [];
		const changes = r.changes.arrow;
		for (let i = 0; i < changes.length; i++) {
			if (!isBack(changes[i])) continue;
			for (let j = i + 1; j < changes.length; j++) {
				const c = changes[j];
				if (c.at - changes[i].at > BACK_SECS) break;
				if (c.who === 'you') break; // the player chose again
				if (c.kind === 'trip' && c.who === 'addon') {
					out.push({ at: c.time, msg: `a trip by itself started ${c.at - changes[i].at} s after the player pressed Back to the guide` });
					break;
				}
			}
		}
		return out;
	},

	// A trip let go of the arrow and the same trip came back within seconds, with no click between: one planner's work
	// passed through other owners and back (trip, objective, trip).
	'no-trip-restart': (r) => {
		const out = [];
		const changes = r.changes.arrow;
		for (let i = 0; i + 2 < changes.length; i++) {
			const trip = changes[i];
			if (trip.kind !== 'trip') continue;
			const off = changes[i + 1];
			if (off.who !== 'addon' || off.kind === 'trip') continue;
			for (let j = i + 2; j < changes.length; j++) {
				const c = changes[j];
				if (c.at - off.at > RESTART_SECS || c.who === 'you') break;
				if (c.kind === 'trip' && c.target === trip.target) {
					out.push({ at: c.time, msg: `the trip let go of the arrow and came back to the same place ${c.at - off.at} s later (via ${off.kind})` });
					break;
				}
			}
		}
		return out;
	},

	// The step reorder put a later step on screen and another mover put the earlier one back soon after, with no click: a
	// placement in play (Own.placeIfMoved: a zone event) dropped the reorder's view while the reorder still believed it
	// showed it (the report of 2026-12-05, Desolace: guide step 39 to 43 by the reorder, back to 39 by placeAgain 5 min
	// later, then 43 again). Scenario rule reorder-view-holds. Only a step change that names the placement in its via counts: older
	// builds log the reorder's own hand-backs as step changes with no reason, which look the same.
	'reorder-view-holds': (r) => {
		const steps = (r.changes && r.changes.step) || [];
		const out = [];
		const stepsOf = (c) => {
			const m = /: guide step (\d+) to guide step (\d+)\b/.exec(c.text);
			return m ? [Number(m[1]), Number(m[2])] : null;
		};
		for (let i = 0; i + 1 < steps.length; i++) {
			const took = steps[i];
			const [from, to] = stepsOf(took) || [];
			if (!(from && to > from && /because the reorder planner/.test(took.text))) continue;
			const back = steps[i + 1];
			const [was, now] = stepsOf(back) || [];
			if (back.who !== 'addon' || was !== to || !(now < to) || !/\bplaceAgain\b|\bplaceIfMoved\b/.test(back.text)) continue;
			if (back.at - took.at <= REORDER_HOLD_SECS) {
				out.push({ at: back.time, msg: `the step reorder showed guide step ${to} and ${back.at - took.at} s later the step went back to ${now} with no click (placed again by the addon)` });
			}
		}
		return out;
	},

	// A planner asked the Course again and again while another held the arrow: the user's report of 2026-12-02 in Thunder
	// Bluff, the arrow that takes lines refused twice a second while the step reorder held the step.
	'no-refusal-storm': (r) => {
		const out = [];
		const refused = movesOf(r).filter((m) => m.result === 'refused');
		let last = {};
		for (let i = 0; i < refused.length; i++) {
			const m = refused[i];
			const key = `${m.who} by ${m.held}`;
			const run = refused.filter((o) => `${o.who} by ${o.held}` === key && o.at >= m.at && o.at - m.at <= REFUSAL_SECS);
			if (run.length >= 3 && !(last[key] != null && m.at - last[key] <= REFUSAL_SECS)) {
				last[key] = m.at;
				out.push({ at: m.time, msg: `the Course refused ${key} ${run.length} times in ${REFUSAL_SECS} s` });
			}
		}
		return out;
	},

	// The arrow took a line and let it go a moment later because the step changed: the same report, a hand-in taken in the
	// poll the reorder handed its step back, let go a second later as "its step or the continent changed".
	'no-quick-line-release': (r) => {
		const out = [];
		const moves = movesOf(r).filter((m) => m.who === 'aim');
		moves.forEach((rel, i) => {
			if (rel.result !== 'released' || !/its step or the continent changed/.test(rel.rest)) return;
			// The take just before the release, in the log's order.
			const took = moves.slice(0, i).filter((m) => m.result === 'done' && rel.at - m.at <= LINE_SECS).pop();
			if (took) out.push({ at: rel.time, msg: `the arrow let go of a line ${rel.at - took.at} s after it took it, because the step on screen changed` });
		});
		return out;
	},

	// The route stays on a boat, zeppelin, airship or tram while the player stands in the place it lands at, past its
	// arrival reach: the ride's end was never seen, and the arrow points back at its dock (the user's report of
	// 2026-12-10, off the Grom'gol zeppelin at Orgrimmar's gate, 242 yd from the tower). Scenario test
	// off_the_zeppelin_before_its_tower_standing_ends_the_ride_report_2026_12_10 in travel.rs.
	'ride-ends-when-off': (r, _card, text) => {
		const lines = String(text || '').split('\n');
		const find = (re) => lines.map((l) => re.exec(l)).find(Boolean);
		const ride = find(/^Travel: ((?:Take|Riding) the (?:boat|zeppelin|airship|tram) to (.+?)) \d+:\d\d\b/);
		const state = find(/^Arrow state: instruction · (\d+) yd to the next point/);
		const where = find(/^Where: (.+?) · map\b/);
		if (!(ride && state && where)) return [];
		const yards = Number(state[1]);
		if (yards <= DOCK_ARRIVE || !where[1].split(', ').includes(ride[2])) return [];
		const last = ((r.changes && r.changes.arrow) || []).slice(-1)[0];
		return [{ at: last ? last.time : '?', msg: `the route stays on "${ride[1]}" with the player in ${where[1]}, ${yards} yd from its dock: the ride's end was not seen` }];
	},

	// An objective the arrow took was handed back as a walk away within seconds: the player had hardly left it.
	'no-quick-walk-away': (r) => {
		const out = [];
		const changes = r.changes.arrow;
		for (let i = 0; i + 1 < changes.length; i++) {
			const [taken, next] = [changes[i], changes[i + 1]];
			if (taken.kind !== 'objective' || next.kind !== 'guide' || next.who !== 'addon') continue;
			if (next.at - taken.at <= QUICK_SECS && /walked away/.test(next.because || '')) {
				out.push({ at: next.time, msg: `the arrow let go of an objective as a walk away ${next.at - taken.at} s after it took it` });
			}
		}
		return out;
	},
};

function lintReport(text) {
	const { card, report } = scoreReport(text);
	const out = [];
	for (const [rule, fn] of Object.entries(RULES)) {
		for (const f of fn(report, card, text)) out.push({ rule, at: f.at, msg: f.msg });
	}
	return out;
}

module.exports = { lintReport, RULES, REORDER_HOLD_SECS, FLIP_SECS, QUICK_SECS, LONG_REST_SECS, REFUSAL_SECS, LINE_SECS };
