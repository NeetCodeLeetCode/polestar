'use strict';
// The routing benchmark's reading side (docs/BENCH.md): parse the rows of rust/crates/forge-addontest/tests/addontest/
// engine-bench.rs, compare two runs, find the first second where two arrow logs part ways. No file or process here, so
// tests/bench.test.js plays them on small rows.

const KEY_FIELDS = ['name', 'kind', 'seed', 'arm'];
// What the baseline keeps of a row: plain numbers that do not depend on the machine.
const KEEP = ['name', 'kind', 'seed', 'arm', 'target', 'reached', 'ref', 'seconds', 'level', 'xp', 'xpPerMin', 'yards', 'handins', 'kills', 'back', 'backLegs', 'legs', 'passes', 'passedNever', 'reversals', 'stuck', 'breaks'];
// The limits of the table. A mode's median this much slower, or one scenario this much slower, is a warning.
const LIMITS = { median: 0.5, scenario: 3, allowMissing: false };
// The rules every run keeps (engine-scenarios.rs assert_rules): a run that breaks one fails, when its base did not.
const MAX_REVERSALS = 1;

const keyOf = (r) => KEY_FIELDS.map((k) => r[k]).join('|');

// Rows from the text of a run (one JSON object a line) or of a baseline file ({ rows: [...] }).
function parse(text) {
	const t = text.trim();
	if (t.startsWith('{') && !t.includes('\n{')) {
		const one = JSON.parse(t);
		if (Array.isArray(one.rows)) return one.rows;
		return [one];
	}
	return t.split('\n').filter((l) => l.trim()).map((l) => JSON.parse(l));
}

// The baseline file's text: the kept fields of each row, one row a line, so a change reads in a diff.
function baselineText(rows) {
	const kept = rows.map((r) => {
		const o = {};
		for (const k of KEEP) if (r[k] !== undefined) o[k] = r[k];
		return o;
	});
	const lines = kept.map((r) => '\t' + JSON.stringify(r));
	return `{\n"version": 1,\n"rows": [\n${lines.join(',\n')}\n]\n}\n`;
}

const median = (xs) => {
	if (!xs.length) return NaN;
	const s = [...xs].sort((a, b) => a - b);
	const m = s.length >> 1;
	return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2;
};

// How much slower the head's run is than the base's: head over base for the seconds. When neither run reached the level
// the seconds are the cap, so the XP at the end decides: base over head. Above 1 is slower.
function ratio(base, head) {
	if (!base.reached && !head.reached) return base.xp / Math.max(1, head.xp);
	return head.seconds / Math.max(1, base.seconds);
}

// The rules a row breaks: { stuck, breaks, reversals } as how much each is over its limit.
function broken(r) {
	return { stuck: r.stuck ? 1 : 0, breaks: r.breaks || 0, reversals: Math.max(0, (r.reversals || 0) - MAX_REVERSALS) };
}

// The words for what the head breaks that the base did not: a rule that is over its limit by more than the base's was.
function newBreaks(base, head) {
	const b = broken(base);
	const h = broken(head);
	const out = [];
	if (h.stuck > b.stuck) out.push(`stuck at ${head.stuckAt ?? '?'}`);
	if (h.breaks > b.breaks) out.push(`${head.breaks} rule break${head.breaks === 1 ? '' : 's'}`);
	if (h.reversals > b.reversals) out.push(`${head.reversals} arrow reversals`);
	return out;
}

const pct = (x) => `${x >= 1 ? '+' : ''}${((x - 1) * 100).toFixed(1)}%`;
const sum = (xs, k) => xs.reduce((a, r) => a + (r[k] || 0), 0);

// Compares two runs of the set. -> { modes, scenarios, failures, warnings, missing, markdown }
function compare(baseRows, headRows, limits = {}) {
	const lim = { ...LIMITS, ...limits };
	const base = new Map(baseRows.map((r) => [keyOf(r), r]));
	const head = new Map(headRows.map((r) => [keyOf(r), r]));
	const pairs = [];
	const missing = [];
	for (const [k, h] of head) {
		const b = base.get(k);
		if (b) pairs.push({ key: k, base: b, head: h, ratio: ratio(b, h) });
		else missing.push(`${k} (not in the base)`);
	}
	// A mode the head did not play (a pull request plays D, F and L; the baseline also holds O and the upstream modes) is not missing.
	const played = new Set(headRows.map((r) => r.arm));
	for (const [k, b] of base) if (!head.has(k) && played.has(b.arm)) missing.push(`${k} (not in the head)`);

	const failures = [];
	// A run the base has and the head, which played that mode, does not: a typo in --only, a dropped scenario, an empty run.
	if (!headRows.length) failures.push('the head has no runs');
	if (!lim.allowMissing) for (const m of missing) if (m.endsWith('(not in the head)')) failures.push(m);
	for (const p of pairs) {
		const now = newBreaks(p.base, p.head);
		if (now.length) failures.push(`${p.key}: ${now.join(', ')}`);
	}

	// A scenario in one mode is the median of its seeds, so one lucky or unlucky seed does not decide.
	const byScenario = new Map();
	for (const p of pairs) {
		const k = `${p.head.name}|${p.head.arm}`;
		if (!byScenario.has(k)) byScenario.set(k, { name: p.head.name, kind: p.head.kind, arm: p.head.arm, pairs: [] });
		byScenario.get(k).pairs.push(p);
	}
	const scenarios = [...byScenario.values()].map((s) => ({
		name: s.name, kind: s.kind, arm: s.arm, seeds: s.pairs.length, capped: s.pairs.filter((p) => !(p.base.reached && p.head.reached)).length,
		ratio: median(s.pairs.map((p) => p.ratio)), worst: Math.max(...s.pairs.map((p) => p.ratio)), best: Math.min(...s.pairs.map((p) => p.ratio)),
		base: s.pairs.map((p) => p.base), head: s.pairs.map((p) => p.head),
	}));

	const modes = [...new Set(scenarios.map((s) => s.arm))].sort().map((arm) => {
		const mine = scenarios.filter((s) => s.arm === arm);
		const heads = mine.flatMap((s) => s.head);
		const bases = mine.flatMap((s) => s.base);
		return {
			arm, scenarios: mine.length, runs: heads.length, median: median(mine.map((s) => s.ratio)),
			faster: mine.filter((s) => s.ratio < 0.995).length, slower: mine.filter((s) => s.ratio > 1.005).length,
			yards: sum(bases, 'yards') ? sum(heads, 'yards') / sum(bases, 'yards') : 1,
			back: sum(bases, 'back') ? sum(heads, 'back') / sum(bases, 'back') : 1,
			passedNever: [sum(bases, 'passedNever'), sum(heads, 'passedNever')],
			reversals: [sum(bases, 'reversals'), sum(heads, 'reversals')],
		};
	});

	const warnings = [];
	for (const m of modes) if ((m.median - 1) * 100 > lim.median) warnings.push(`Mode ${m.arm}: the median scenario is ${pct(m.median)} slower, over the ${lim.median}% limit.`);
	for (const s of scenarios) if ((s.ratio - 1) * 100 > lim.scenario) warnings.push(`${s.name} in mode ${s.arm}: ${pct(s.ratio)} slower (median of ${s.seeds} seeds), over the ${lim.scenario}% limit.`);

	return { modes, scenarios, failures, warnings, missing, markdown: markdown({ modes, scenarios, failures, warnings, missing }, lim) };
}

function markdown(c, lim) {
	const out = ['## Routing benchmark', ''];
	out.push('Time to the target level, head over base: below +0.0% is faster. A scenario is the median of its seeds.', '');
	out.push('| Mode | Scenarios | Median | Faster | Slower | Yards | Back-walk | Passes never returned | Reversals |', '|---|---|---|---|---|---|---|---|---|');
	for (const m of c.modes) {
		out.push(`| ${m.arm} | ${m.scenarios} | ${pct(m.median)} | ${m.faster} | ${m.slower} | ${pct(m.yards)} | ${pct(m.back)} | ${m.passedNever[0]} to ${m.passedNever[1]} | ${m.reversals[0]} to ${m.reversals[1]} |`);
	}
	out.push('');
	const arms = c.modes.map((m) => m.arm);
	const names = [...new Set(c.scenarios.map((s) => s.name))];
	out.push(`| Scenario | Kind | ${arms.join(' | ')} |`, `|---|---|${arms.map(() => '---').join('|')}|`);
	for (const name of names) {
		const mine = c.scenarios.filter((s) => s.name === name);
		const cell = (arm) => {
			const s = mine.find((x) => x.arm === arm);
			if (!s) return '-';
			const spread = s.seeds > 1 ? ` (${pct(s.best)} to ${pct(s.worst)})` : '';
			return `${pct(s.ratio)}${spread}${s.capped ? ' xp' : ''}`;
		};
		out.push(`| ${name} | ${mine[0].kind} | ${arms.map(cell).join(' | ')} |`);
	}
	out.push('');
	if (c.failures.length) out.push('Failed:', ...c.failures.map((f) => `- ${f}`), '');
	if (c.warnings.length) out.push('Warnings:', ...c.warnings.map((w) => `- ${w}`), '');
	if (c.missing.length) out.push('Not compared:', ...c.missing.slice(0, 20).map((m) => `- ${m}`), c.missing.length > 20 ? `- and ${c.missing.length - 20} more` : '', '');
	if (!c.failures.length && !c.warnings.length) out.push(`No rule broken, no run missing and no limit passed (median ${lim.median}%, scenario ${lim.scenario}%).`, '');
	out.push('A scenario marked xp has no level to reach (deep starts play two hours) or did not reach it in one of the runs: its number is the XP at the end.');
	return out.join('\n');
}

// The comparisons of the scorecard: [label, base mode, head mode]. UD is upstream's own addon (tools/bench.js scorecard;
// it has no Fastest XP, no step reorder and no Live order, so it has one mode), D, F and L the fork's modes, O the fork
// with every switch off.
const PAIRS = [
	['Fork defaults against upstream', 'UD', 'D'],
	['Fork Fastest XP against upstream', 'UD', 'F'],
	['Fork Fastest XP with Live order against upstream', 'UD', 'L'],
	['Fork with every switch off against upstream (the two must match)', 'UD', 'O'],
];

// Each pair of PAIRS that the rows can answer, as the compare reads it. -> { pairs, markdown }
function scorecard(rows) {
	const pairs = [];
	for (const [label, baseArm, headArm] of PAIRS) {
		const retag = (arm) => rows.filter((r) => r.arm === arm).map((r) => ({ ...r, arm: label }));
		const base = retag(baseArm);
		const head = retag(headArm);
		if (!base.length || !head.length) continue;
		const c = compare(base, head);
		const m = c.modes[0];
		if (!m) continue;
		const kinds = {};
		for (const kind of ['fresh', 'mid', 'returning']) {
			const mine = c.scenarios.filter((s) => s.kind === kind);
			if (mine.length) kinds[kind] = median(mine.map((s) => s.ratio));
		}
		pairs.push({ label, baseArm, headArm, runs: m.runs, median: m.median, faster: m.faster, slower: m.slower, scenarios: m.scenarios, yards: m.yards, back: m.back, kinds, failures: c.failures });
	}
	const out = ['## Scorecard', '', 'Time to the target level of each fork mode against upstream next, and of the fork against itself. Below +0.0% is faster. A scenario is the median of its seeds; a row is the median of the scenarios.', ''];
	out.push('| Comparison | Scenarios | Median | Fresh | Deep (XP) | Returning | Faster | Slower | Yards | Back-walk |', '|---|---|---|---|---|---|---|---|---|---|');
	const k = (p, kind) => (p.kinds[kind] === undefined ? '-' : pct(p.kinds[kind]));
	for (const p of pairs) out.push(`| ${p.label} | ${p.scenarios} | ${pct(p.median)} | ${k(p, 'fresh')} | ${k(p, 'mid')} | ${k(p, 'returning')} | ${p.faster} | ${p.slower} | ${pct(p.yards)} | ${pct(p.back)} |`);
	out.push('', 'Upstream is the pinned commit of fitzforge/polestar next that the fork last merged (tests/fixtures/bench/upstream.txt). It plays with the fork\'s player and test code, so the only difference is the addon. Upstream has one mode: Fastest XP, the step reorder and Live order are the fork\'s.');
	return { pairs, markdown: out.join('\n') };
}

// A row's levelAt as a list by level: the Lua table comes as a list from level 1 or as fields.
function levelTimes(row) {
	const v = row.levelAt;
	if (!v) return {};
	if (Array.isArray(v)) return Object.fromEntries(v.map((t, i) => [i + 1, t]).filter(([, t]) => t != null));
	return v;
}

const sameStop = (a, b) => a.key === b.key && a.kind === b.kind && a.quest === b.quest;

// Where two arrow logs part ways: the first change of the arrow that is not the same in both. -> { index, a, b, before, after } or null
function diverge(a, b, window = 3) {
	const la = a.arrowLog || [];
	const lb = b.arrowLog || [];
	const n = Math.min(la.length, lb.length);
	let i = 0;
	while (i < n && sameStop(la[i], lb[i])) i++;
	if (i === n && la.length === lb.length) return null;
	return { index: i, a: la[i] || null, b: lb[i] || null, afterA: la.slice(i + 1, i + 1 + window), afterB: lb.slice(i + 1, i + 1 + window), before: la.slice(Math.max(0, i - 2), i) };
}

const stop = (e) => (e ? `step ${e.key} ${e.kind || '?'} quest ${e.quest ?? '-'}` : 'the log ends');
const because = (e) => {
	if (!e) return '';
	const parts = [];
	if (e.from) parts.push(`arrow from ${e.from}`);
	if (e.who) parts.push(`${e.who}: ${e.why ?? '?'}`);
	if (e.reorder) parts.push(`reorder: ${e.reorder}`);
	if (e.aim) parts.push(`aim: ${e.aim}`);
	return parts.length ? ` (${parts.join('; ')})` : '';
};

// The text of a divergence between two runs of one scenario. a and b are rows with an arrowLog.
function divergeText(a, b) {
	const label = (r) => `${r.name} seed ${r.seed} mode ${r.arm}`;
	const out = [`A: ${label(a)}, ${a.seconds} s, level ${a.level}`, `B: ${label(b)}, ${b.seconds} s, level ${b.level}`];
	if (!(a.arrowLog || []).length || !(b.arrowLog || []).length) return [...out, 'A run has no arrow log: play the bench with --trace.'].join('\n');
	if (a.arrowLogCapped || b.arrowLogCapped) out.push('A run has more arrow changes than the log keeps: a divergence at the end of the log may be the log\'s end.');
	const d = diverge(a, b);
	if (!d) out.push('The arrow went to the same places in the same order in both runs.');
	else {
		const t = (e) => (e ? `${e.t} s, level ${e.level}` : 'the end');
		out.push('', `The arrows part at change ${d.index + 1}.`);
		for (const e of d.before) out.push(`  both: ${e.t} s step ${e.key} ${e.kind || '?'} quest ${e.quest ?? '-'}`);
		out.push(`  A at ${t(d.a)}: ${stop(d.a)}${because(d.a)}`, `  B at ${t(d.b)}: ${stop(d.b)}${because(d.b)}`);
		for (const [name, list] of [['A next', d.afterA], ['B next', d.afterB]]) for (const e of list) out.push(`  ${name}: ${e.t} s ${stop(e)}`);
	}
	const ta = levelTimes(a);
	const tb = levelTimes(b);
	const levels = Object.keys(ta).filter((l) => tb[l] != null).map(Number).sort((x, y) => x - y);
	if (levels.length) {
		out.push('', 'Seconds at each level (A, B, B over A):');
		for (const l of levels) out.push(`  level ${l}: ${Math.round(ta[l])}, ${Math.round(tb[l])}, ${pct(tb[l] / Math.max(1, ta[l]))}`);
	}
	const r = ratio(a, b);
	const how = Math.abs(r - 1) < 0.0005 ? 'the same as A' : `${Math.abs((r - 1) * 100).toFixed(1)}% ${r > 1 ? 'slower' : 'faster'} than A`;
	out.push('', `At the end: B is ${how} (${a.reached && b.reached ? 'time to the level' : 'XP at the end'}).`);
	return out.join('\n');
}

// The rules one row breaks on its own, for a baseline that must not hold a broken run.
const newBreaksOf = (r) => newBreaks({}, r);

module.exports = { newBreaksOf, newBreaks, KEEP, LIMITS, PAIRS, parse, baselineText, compare, scorecard, diverge, divergeText, keyOf, ratio, broken, median, pct };
