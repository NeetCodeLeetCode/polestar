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
// The number after `key` in a decision's "numbers:" line, or null.
const numberOf = (d, key) => {
	const m = new RegExp(`(?:^|[ ,])${key} (-?[\\d.]+)`).exec((d.detail || []).join(' '));
	return m ? Number(m[1]) : null;
};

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
