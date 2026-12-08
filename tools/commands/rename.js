'use strict';
// `rename`: the scripted rename of the project name. The map is tools/rename/map.json; the engine is tools/lib/rename/.
//   plan   dry run: counts, protected hits, moves, collisions. Writes nothing.
//   apply  write the changes (content first, then moves; --phase content|moves runs one of them).
//   check  exit 1 while an unprotected old name is left. The strict gate runs this.
//   mirror add the renamed copy of an upstream tree to a mirror branch (--branch, --ref or --tree, --init for the first one).
//   link   merge the mirror branch once with the ours strategy, so later merges carry only new upstream changes.
//   patch  rewrite a patch made before the rename: rename patch <file> [--out <file>].
// One script serves the tree, a pull request branch and a downloaded pack: pass --root <dir>.

const fs = require('node:fs');
const path = require('node:path');
const rules = require('../lib/rename/rules');
const { buildPlan, applyPlan, checkTree } = require('../lib/rename/plan');
const { planSummary, planText, checkText } = require('../lib/rename/report');
const mirror = require('../lib/rename/mirror');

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
		else if (a === '--branch') opts.branch = argv[++i];
		else if (a === '--ref') opts.ref = argv[++i];
		else if (a === '--tree') opts.tree = path.resolve(argv[++i]);
		else if (a === '--label') opts.label = argv[++i];
		else if (a === '--init') opts.init = true;
		else rest.push(a);
	}
	opts.verb = rest[0] || 'plan';
	opts.arg = rest[1];
	return opts;
}

function run(argv) {
	const opts = parse(argv);
	if (!['plan', 'apply', 'check', 'mirror', 'link', 'patch'].includes(opts.verb)) {
		console.error(module.exports.usage);
		return 2;
	}
	if (['mirror', 'link', 'patch'].includes(opts.verb)) return runGit(opts);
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

function runGit(opts) {
	try {
		if (opts.verb === 'patch') {
			if (!opts.arg) throw new Error('rename patch <file> [--out <file>]');
			const out = mirror.rewritePatch(fs.readFileSync(opts.arg, 'latin1'), opts.map);
			if (opts.out) fs.writeFileSync(opts.out, out, 'latin1');
			else process.stdout.write(Buffer.from(out, 'latin1'));
			return 0;
		}
		if (!opts.branch) throw new Error(`rename ${opts.verb} needs --branch <name>`);
		if (opts.verb === 'link') console.log(`linked: ${mirror.link(opts.root, opts).head}`);
		else {
			const done = mirror.mirror(opts.root, { branch: opts.branch, ref: opts.ref, dir: opts.tree, init: opts.init, label: opts.label, map: opts.map });
			console.log(`mirror ${done.init ? 'started' : 'updated'}: ${done.branch} at ${done.commit}`);
		}
		return 0;
	} catch (err) {
		console.error(`rename ${opts.verb}: ${err.message}`);
		return 1;
	}
}

module.exports = {
	name: 'rename',
	summary: 'Plan, apply or check the scripted project rename (tools/rename/map.json)',
	usage: [
		'rename <plan|apply|check> [--root <dir>] [--scope <ids>] [--phase content|moves] [--json] [--out <file>]',
		'rename mirror --branch <name> (--ref <git ref> | --tree <folder>) [--init] [--label <text>] [--root <repo>]',
		'rename link --branch <name> [--root <repo>]',
		'rename patch <file> [--out <file>]',
	].join('\n       '),
	run,
};
