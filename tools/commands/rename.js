'use strict';
// `rename`: the scripted rename of the project name. The map is tools/rename/map.json; the engine is tools/lib/rename/.
//   plan   dry run: counts, protected hits, moves, collisions. Writes nothing.
//   apply  write the changes (content first, then moves; --phase content|moves runs one of them).
//   check  exit 1 while an unprotected old name is left. The strict gate runs this.
// One script serves the tree, a pull request branch and a downloaded pack: pass --root <dir>.

const fs = require('node:fs');
const path = require('node:path');
const rules = require('../lib/rename/rules');
const { buildPlan, applyPlan, checkTree } = require('../lib/rename/plan');
const { planSummary, planText, checkText } = require('../lib/rename/report');

function parse(argv) {
	const opts = { root: path.resolve(__dirname, '..', '..'), scopes: [], json: false, phase: 'all', out: null };
	const rest = [];
	for (let i = 0; i < argv.length; i++) {
		const a = argv[i];
		if (a === '--root') opts.root = path.resolve(argv[++i]);
		else if (a === '--scope') opts.scopes = String(argv[++i]).split(',').filter(Boolean);
		else if (a === '--phase') opts.phase = argv[++i];
		else if (a === '--json') opts.json = true;
		else if (a === '--out') opts.out = path.resolve(argv[++i]);
		else if (a === '--map') opts.map = path.resolve(argv[++i]);
		else rest.push(a);
	}
	opts.verb = rest[0] || 'plan';
	return opts;
}

function run(argv) {
	const opts = parse(argv);
	if (!['plan', 'apply', 'check'].includes(opts.verb)) {
		console.error('usage: rename <plan|apply|check> [--root <dir>] [--scope outer,namespace,prose,paths] [--phase content|moves] [--json] [--out <file>]');
		return 2;
	}
	const loaded = rules.load(opts.map);
	const known = new Set([...loaded.scopes.map((s) => s.id), loaded.pathScope]);
	for (const s of opts.scopes) {
		if (!known.has(s)) {
			console.error(`unknown scope "${s}"; known: ${[...known].join(', ')}`);
			return 2;
		}
	}
	if (opts.verb === 'check') {
		const check = checkTree(opts.root, loaded);
		console.log(opts.json ? JSON.stringify(check, null, 2) : checkText(check));
		return check.files.length || check.paths.length ? 1 : 0;
	}
	const plan = buildPlan(opts.root, loaded, { scopes: opts.scopes });
	if (plan.collisions.length) {
		console.error(planText(planSummary(plan, opts.scopes)));
		console.error('refusing: path collisions');
		return 1;
	}
	const summary = planSummary(plan, opts.scopes);
	if (opts.verb === 'plan') {
		const text = opts.json ? JSON.stringify(summary, null, 2) : planText(summary);
		if (opts.out) fs.writeFileSync(opts.out, `${text}\n`);
		console.log(text);
		return 0;
	}
	const done = applyPlan(opts.root, plan, { phase: opts.phase });
	console.log(`rename: wrote ${done.written} files, moved ${done.moved} paths (${opts.phase})`);
	return 0;
}

module.exports = {
	name: 'rename',
	summary: 'Plan, apply or check the scripted project rename (tools/rename/map.json)',
	usage: 'rename <plan|apply|check> [--root <dir>] [--scope <ids>] [--phase content|moves] [--json] [--out <file>]',
	run,
};
