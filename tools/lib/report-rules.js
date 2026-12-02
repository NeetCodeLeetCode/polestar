'use strict';
// The rules of the scenario tests (tests/lua/scenario_rules.lua) that a pasted routing report can show. A report
// holds the last 16 arrow changes with the reason behind each, so it can show an arrow that flips and a line let go as
// a walk away soon after it was taken, not where the player stood. docs/SCENARIOS.md.
//
//   const { lintReport } = require('./lib/report-rules');
//   lintReport(text) -> [{ rule, at, msg }]     at: the time of day of the change; empty when no rule broke
//
// To add a rule: add a function to RULES. It gets the parsed report and its scorecard and returns a list of { at, msg }.

const { scoreReport } = require('./report-score');

// Seconds in which an arrow that goes A, B, A counts as flipping, as in the scenario rule no-flip-flop.
const FLIP_SECS = 30;
// Seconds after an objective was taken in which a walk away from it is suspect: the player was still near it.
const QUICK_SECS = 20;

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

// Times what the guide for the level pays that a place in the world must pay to win over it (Bar.LEAVE).
const LEVEL_BAR = 1.5;

// Whether an arrow change is the player's Back: the guide's own goal again, by a click, because a trip ended.
const isBack = (c) => c.who === 'you' && c.kind === 'guide' && /trip ended/.test(c.because || '');

const RULES = {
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
		for (const f of fn(report, card)) out.push({ rule, at: f.at, msg: f.msg });
	}
	return out;
}

module.exports = { lintReport, RULES, FLIP_SECS, QUICK_SECS, LONG_REST_SECS };
