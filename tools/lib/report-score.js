'use strict';
// Scores a routing report (tools/lib/routing-report.js reads it) and keeps the scores in a running log, so builds
// can be compared. A pasted report is one moment of play: the arrow log holds the last 16 changes, so a score covers
// a few minutes. A report built from the session log (tools/lib/session-log.js) holds every change of a session.
//
//   const { scoreReport, formatCard, appendEntry, readLog, formatHistory } = require('./lib/report-score');
//
// docs/SCORECARD.md explains each number and what the report lacks.

const crypto = require('crypto');
const fs = require('fs');
const path = require('path');
const { parseReport } = require('./routing-report');

const VERSION = 1;
// A session this long with no XP and no quest counts as no progress.
const NO_PROGRESS_SECONDS = 300;
// A Course decision kept this many polls in a row counts as a hold.
const HOLD_POLLS = 10;
// Reasons that mean nothing to move, not a hold on a move.
const IDLE_REASONS = /^(no objective lines to weigh|fewer than two steps can move|in combat)/;

function reportId(report) {
	return crypto.createHash('sha1').update(report.lines.join('\n')).digest('hex').slice(0, 12);
}

const add = (map, key, n = 1) => { map[key] = (map[key] || 0) + n; };
const round = (n, places = 1) => (n == null ? null : Math.round(n * 10 ** places) / 10 ** places);

// The arrow: who moved it, how often it turned back, and how long it stayed off the guide's goal.
function scoreArrow(r) {
	const changes = r.changes.arrow;
	const byWho = { you: 0, addon: 0, other: 0 };
	const byKind = {};
	for (const c of changes) {
		byWho[c.who]++;
		add(byKind, c.kind);
	}

	// A flip: the arrow goes from A to B and back to A. The move that returned it is the one that gets the blame.
	// An entry with no arrow is no target: the arrow ended there, so A, no arrow, A is no flip.
	const key = (c) => `${c.kind}|${c.target}`;
	const flips = [];
	for (let i = 2; i < changes.length; i++) {
		const [a, b, c] = [changes[i - 2], changes[i - 1], changes[i]];
		if (a.kind !== 'none' && b.kind !== 'none' && key(a) === key(c) && key(a) !== key(b)) flips.push({ at: c.time, seconds: c.at - a.at, via: b.kind, by: c.who });
	}

	// Time on each target runs from its change to the next change, and the last one to the moment of the report.
	// An entry with no arrow ends the target before it and holds no time. A report with no arrow leaves the last
	// target out when no such entry follows it.
	const seconds = { guide: 0, offYou: 0, offAddon: 0, offOther: 0 };
	changes.forEach((c, i) => {
		const end = i + 1 < changes.length ? changes[i + 1].at : (r.arrow.none ? null : r.reportAt);
		if (end == null) return;
		const d = Math.max(0, end - c.at);
		if (c.kind === 'none') return;
		if (c.kind === 'guide') seconds.guide += d;
		else seconds[c.who === 'you' ? 'offYou' : c.who === 'addon' ? 'offAddon' : 'offOther'] += d;
	});
	const off = seconds.offYou + seconds.offAddon + seconds.offOther;
	const covered = off + seconds.guide;

	return {
		changes: changes.length,
		logFull: !r.wholeSession && changes.length >= 16,
		byWho,
		byKind,
		flips: flips.length,
		flipList: flips,
		coveredSeconds: covered,
		onGuideSeconds: seconds.guide,
		offGuideSeconds: off,
		offGuideByAddonSeconds: seconds.offAddon,
		offGuideByYouSeconds: seconds.offYou,
		offGuideShare: covered > 0 ? round(off / covered, 3) : null,
		noArrowNow: r.arrow.none,
		fartherNowSeconds: r.arrow.farther,
	};
}

// A Next stop trip against the guide's own goal. Worse means farther than the guide's goal when the guide still fits
// the level, or when the guide's goal is on the same map as the trip (the guide's point was nearer, so the trip walks
// farther for the same place).
function scoreNextStop(r) {
	const w = r.nextStop.weighed;
	const places = w ? w.places : [];
	const chosen = places.find((p) => p.outcome === 'chosen') || null;
	const runnerUp = places.find((p) => p.outcome === 'lost') || null;
	const trip = r.trip && /Next stop/.test(r.trip.text) ? r.trip : null;
	const guideSeconds = r.guideGoal.seconds;
	const extra = trip && trip.seconds != null && guideSeconds != null ? trip.seconds - guideSeconds : null;
	const sameMap = trip && trip.map != null && trip.map === r.guideGoal.map;
	const worse = extra == null ? null : extra > 0 && (!r.course.past || Boolean(sameMap));
	return {
		cardShown: r.nextStop.cardShown,
		places: w && w.ranked != null ? w.ranked : places.length,
		choice: chosen ? chosen.name : null,
		rate: chosen ? chosen.rate : null,
		runnerUp: runnerUp ? runnerUp.name : null,
		runnerUpRate: runnerUp ? runnerUp.rate : null,
		margin: chosen && runnerUp && runnerUp.rate > 0 ? round(chosen.rate / runnerUp.rate, 2) : null,
		trip: Boolean(trip),
		tripSeconds: trip ? trip.seconds : null,
		guideSeconds,
		extraSeconds: extra,
		guidePast: r.course.past,
		sameMapAsGuide: Boolean(sameMap),
		worseThanGuide: worse,
	};
}

// Steps that do not move: a done step on screen, a step with work but no goal, a long session with no gain, and
// Course decisions kept for many polls.
function scoreHeld(r) {
	const held = [];
	const goals = r.step ? r.step.goals : [];
	const lastStep = r.changes.step.length ? r.changes.step[r.changes.step.length - 1] : null;
	if (goals.length && goals.every((g) => g.state === 'done')) {
		held.push({ kind: 'step-done-not-advancing', step: r.step.n, guideStep: r.step.guideStep, sinceStepChangeSeconds: lastStep ? lastStep.ago : null, arrowNone: r.arrow.none, guideGoalNone: r.guideGoal.none });
	} else if (r.guideGoal.none && goals.some((g) => g.state !== 'done')) {
		held.push({ kind: 'no-guide-goal', step: r.step.n, guideStep: r.step.guideStep });
	}
	const s = r.session;
	if (s && s.seconds >= NO_PROGRESS_SECONDS && s.xp === 0 && s.quests === 0) held.push({ kind: 'no-progress', seconds: s.seconds });
	for (const d of r.course.decisions) {
		if (d.kept && d.polls >= HOLD_POLLS && !IDLE_REASONS.test(d.reason)) held.push({ kind: 'kept', who: d.who, reason: d.reason, polls: d.polls });
	}
	return held;
}

function scoreErrors(r) {
	const kinds = {};
	for (const l of r.log) {
		const m = /^(unknown event|ground|Arrival|Walk)\b/.exec(l.text);
		add(kinds, m ? m[1] : l.text.slice(0, 24));
	}
	const noise = kinds['unknown event'] || 0;
	return { lua: r.errors ? r.errors.count : null, logLines: r.log.length, logWarnings: r.log.length - noise, logKinds: kinds };
}

// What the report cannot tell. Each entry names the field and what it blocks.
function missingFields(r, opts) {
	const missing = [];
	if (!opts.build && !(r.build && r.build.stamp)) missing.push({ field: 'build hash', blocks: 'comparing builds (the report has a version and a client only; pass --build)' });
	if (!(r.finishedQuests && r.finishedQuests.ids.length)) missing.push({ field: 'finished quests', blocks: 'replaying the report in the simulator (the quest log lists open quests only)' });
	if (r.nextStop.weighed) missing.push({ field: "the guide's own rate at a Next stop look", blocks: 'scoring a trip against the guide in XP a minute (only seconds are known)' });
	return missing;
}

function scoreReport(text, opts = {}) {
	const r = typeof text === 'string' ? parseReport(text) : text;
	const card = {
		v: VERSION,
		build: opts.build || (r.build && r.build.stamp) || 'unknown',
		game: r.build ? { version: r.build.version, client: r.build.client } : null,
		who: r.who ? { race: r.who.race, class: r.who.class, level: r.who.level, levelPct: r.who.levelPct } : null,
		guide: r.guide ? r.guide.key : null,
		step: r.step ? { n: r.step.n, of: r.step.of, guideStep: r.step.guideStep } : null,
		moved: r.moved,
		arrow: scoreArrow(r),
		nextStop: scoreNextStop(r),
		held: scoreHeld(r),
		errors: scoreErrors(r),
		progress: r.session ? { seconds: r.session.seconds, xp: r.session.xp, quests: r.session.quests, kills: r.session.kills, xpEvents: r.xpEvents } : null,
		missing: missingFields(r, opts),
	};
	card.flags = flagsOf(card);
	return { id: reportId(r), card, report: r };
}

// The lines worth a look, one short sentence each.
function flagsOf(card) {
	const flags = [];
	const a = card.arrow;
	for (const h of card.held) {
		if (h.kind === 'step-done-not-advancing') flags.push(`step ${h.step} is done but does not advance${h.arrowNone ? ' (no arrow, no guide goal)' : ''}`);
		if (h.kind === 'no-guide-goal') flags.push(`step ${h.step} has work but the guide has no goal`);
		if (h.kind === 'no-progress') flags.push(`no XP and no quest in ${h.seconds} s of play`);
	}
	if (a.flips) flags.push(`the arrow turned back ${a.flips} time${a.flips === 1 ? '' : 's'}${a.flipList.some((f) => f.by === 'addon') ? ' (the addon turned it back)' : ''}`);
	if (a.offGuideByAddonSeconds >= 30) flags.push(`the addon kept the arrow off the guide for ${a.offGuideByAddonSeconds} s`);
	if (card.nextStop.worseThanGuide) flags.push(`the Next stop trip is ${card.nextStop.extraSeconds} s farther than the guide's goal${card.nextStop.sameMapAsGuide ? ' on the same map' : ', which still fits'}`);
	if (card.errors.lua) flags.push(`${card.errors.lua} Lua error${card.errors.lua === 1 ? '' : 's'}`);
	return flags;
}

const seconds = (n) => (n == null ? 'unknown' : `${n} s`);
const pct = (n) => (n == null ? 'unknown' : `${Math.round(n * 100)}%`);
const counts = (map) => Object.entries(map).filter(([, n]) => n).map(([k, n]) => `${k} ${n}`).join(', ') || 'none';

// The scorecard as text lines.
function formatCard(card, id) {
	const a = card.arrow;
	const n = card.nextStop;
	const who = card.who ? `${card.who.race} ${card.who.class} ${card.who.level} (${card.who.levelPct}%)` : 'unknown character';
	const lines = [];
	lines.push(`Scorecard${id ? ` ${id}` : ''} · build ${card.build} · ${who} · ${card.guide || 'no guide'}${card.step ? ` step ${card.step.n}/${card.step.of}` : ''}`);
	lines.push(`Arrow changes: ${a.changes}${a.logFull ? ' (log full, older ones are lost)' : ''} · by you ${a.byWho.you}, by the addon ${a.byWho.addon} · ${counts(a.byKind)}`);
	lines.push(`Flips: ${a.flips}${a.flipList.map((f) => ` · back to the same target in ${f.seconds} s, turned back by ${f.by === 'you' ? 'you' : 'the addon'}, via ${f.via}`).join('')}`);
	if (a.coveredSeconds) lines.push(`Off the guide's goal: ${seconds(a.offGuideSeconds)} of ${seconds(a.coveredSeconds)} (${pct(a.offGuideShare)}) · addon ${seconds(a.offGuideByAddonSeconds)}, you ${seconds(a.offGuideByYouSeconds)}`);
	else lines.push('Off the guide\'s goal: no time measured (no arrow change, or no arrow now)');
	if (a.fartherNowSeconds != null) lines.push(`Arrow now: ${Math.abs(a.fartherNowSeconds)} s ${a.fartherNowSeconds >= 0 ? 'farther' : 'closer'} than the guide's goal by the travel planner`);
	if (n.choice) {
		const tripText = n.trip ? ` · trip ${seconds(n.tripSeconds)} against the guide's ${seconds(n.guideSeconds)} (${n.extraSeconds >= 0 ? '+' : ''}${n.extraSeconds} s) · guide past this level: ${n.guidePast ? 'yes' : 'no'} · same map as the guide's goal: ${n.sameMapAsGuide ? 'yes' : 'no'} · ${n.worseThanGuide ? 'WORSE than the guide' : 'fits'}` : ` · card ${n.cardShown ? 'shown' : 'not shown'}`;
		lines.push(`Next stop: ${n.choice} at ${n.rate}% a minute${n.margin ? `, ${n.margin}x ${n.runnerUp}` : ''} · ${n.places} places ranked${tripText}`);
	} else {
		lines.push('Next stop: no look in the report');
	}
	const held = card.held.map((h) => (h.kind === 'kept' ? `${h.who} kept "${h.reason}" ${h.polls} polls` : h.kind === 'no-progress' ? `no progress in ${h.seconds} s` : h.kind === 'step-done-not-advancing' ? `step ${h.step} done, not advancing${h.sinceStepChangeSeconds != null ? ` (${h.sinceStepChangeSeconds} s since its last change)` : ''}` : `${h.kind} step ${h.step}`));
	lines.push(`Held or stuck: ${held.length ? held.join(' · ') : 'none'}`);
	lines.push(`Moved by: guide changes you ${card.moved.guide.you} / addon ${card.moved.guide.addon} · step changes you ${card.moved.step.you} / addon ${card.moved.step.addon}`);
	lines.push(`Errors: ${card.errors.lua == null ? 'not in the report' : card.errors.lua} Lua · ${card.errors.logWarnings} log warnings of ${card.errors.logLines} lines`);
	if (card.progress) lines.push(`Progress: session ${card.progress.seconds} s · ${card.progress.xp} XP · ${card.progress.quests} quests · ${card.progress.kills} kills`);
	lines.push(`Flags: ${card.flags.length ? card.flags.join('; ') : 'none'}`);
	lines.push(`Missing from the report: ${card.missing.map((m) => m.field).join('; ') || 'nothing'}`);
	return lines;
}

// The running log: one JSON line for each scored report.
function readLog(file) {
	if (!fs.existsSync(file)) return [];
	return fs.readFileSync(file, 'utf8').split('\n').filter((l) => l.trim()).map((l) => JSON.parse(l));
}

// Adds an entry. A report already in the log under the same build is skipped. -> true when added
function appendEntry(file, entry) {
	const log = readLog(file);
	if (log.some((e) => e.reportId === entry.reportId && e.build === entry.build)) return false;
	fs.mkdirSync(path.dirname(file), { recursive: true });
	fs.appendFileSync(file, `${JSON.stringify(entry)}\n`);
	return true;
}

function makeEntry(scored, opts = {}) {
	return { v: VERSION, at: opts.now || new Date().toISOString(), build: scored.card.build, label: opts.label || null, reportId: scored.id, card: scored.card };
}

// Totals for each build, in the order the builds first appear.
function rollup(entries) {
	const builds = new Map();
	for (const e of entries) {
		const b = builds.get(e.build) || { build: e.build, reports: 0, changes: 0, flips: 0, covered: 0, offAddon: 0, offYou: 0, worseTrips: 0, trips: 0, held: 0, errors: 0, warnings: 0, flagged: 0 };
		const c = e.card;
		b.reports++;
		b.changes += c.arrow.changes;
		b.flips += c.arrow.flips;
		b.covered += c.arrow.coveredSeconds;
		b.offAddon += c.arrow.offGuideByAddonSeconds;
		b.offYou += c.arrow.offGuideByYouSeconds;
		b.trips += c.nextStop.trip ? 1 : 0;
		b.worseTrips += c.nextStop.worseThanGuide ? 1 : 0;
		b.held += c.held.filter((h) => h.kind !== 'kept').length;
		b.errors += c.errors.lua || 0;
		b.warnings += c.errors.logWarnings;
		b.flagged += c.flags.length ? 1 : 0;
		builds.set(e.build, b);
	}
	return [...builds.values()];
}

// The log as a Markdown page: the totals for each build, then each report.
function formatHistory(entries) {
	const out = ['# Routing scorecards', '', 'One line for each pasted routing report. Lower is better for flips, time off the guide, worse trips, held steps and errors.', ''];
	out.push('## By build', '', '| Build | Reports | Arrow changes | Flips | Addon off the guide (s) | You off the guide (s) | Worse trips | Held or stuck | Lua errors | Log warnings | Reports with a flag |', '|---|---|---|---|---|---|---|---|---|---|---|');
	for (const b of rollup(entries)) out.push(`| ${b.build} | ${b.reports} | ${b.changes} | ${b.flips} | ${b.offAddon} of ${b.covered} | ${b.offYou} | ${b.worseTrips} of ${b.trips} | ${b.held} | ${b.errors} | ${b.warnings} | ${b.flagged} |`);
	out.push('', '## Each report', '', '| Scored at | Build | Character | Guide step | Arrow changes | Flips | Addon off (s) | Extra trip (s) | Flags |', '|---|---|---|---|---|---|---|---|---|');
	for (const e of entries) {
		const c = e.card;
		const who = c.who ? `${c.who.race} ${c.who.class} ${c.who.level}` : '-';
		out.push(`| ${e.at.slice(0, 16).replace('T', ' ')} | ${e.build} | ${who} | ${c.step ? `${c.step.n}/${c.step.of}` : '-'} | ${c.arrow.changes} | ${c.arrow.flips} | ${c.arrow.offGuideByAddonSeconds} | ${c.nextStop.extraSeconds == null ? '-' : c.nextStop.extraSeconds} | ${c.flags.join('; ') || '-'}${e.label ? ` (${e.label})` : ''} |`);
	}
	out.push('', 'A report covers a few minutes (the arrow log keeps 16 changes). Compare builds over many reports.', '');
	return out.join('\n');
}

module.exports = { scoreReport, formatCard, readLog, appendEntry, makeEntry, rollup, formatHistory, VERSION, NO_PROGRESS_SECONDS, HOLD_POLLS };
