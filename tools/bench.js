#!/usr/bin/env node
'use strict';
// The routing benchmark (docs/BENCH.md): a fixed set of simulated runs that every build plays the same way.
//
//   node tools/bench.js run [--out runs.jsonl] [--seeds 1-3] [--arms D,F,L] [--kinds fresh,mid,returning] [--only NAME]
//                           [--trace] [--lua LUA] [--jobs N] [--bin PATH] [--cwd CHECKOUT]
//       plays the set (rust/crates/forge-addontest/tests/addontest/engine-bench.rs) and writes one JSON line a run.
//       --bin plays a built test binary (a copy that a rebuild leaves alone) in place of cargo. The binary reads the
//       addon and the Lua stubs of the checkout it runs in: --cwd names another checkout (the base of a pull request).
//   node tools/bench.js compare BASE HEAD [--md FILE] [--median 0.5] [--scenario 3]
//       a table of HEAD against BASE (a run or the baseline). Exit 1 when HEAD breaks a rule that BASE kept.
//   node tools/bench.js baseline [RUNS.jsonl]
//       writes tests/fixtures/bench/baseline.json from RUNS.jsonl, or from a new run of the set.
//   node tools/bench.js whatif --set behavior.key=value [--set ...] [--lua LUA] [--arms F,L] [--only NAME]
//       plays the set with settings changed and compares it with the baseline. Nothing in the addon changes.
//   node tools/bench.js diverge A B --name NAME [--seed 1] [--arm F] [--arm-b L]
//       the first change of the arrow that A and B do not share, with the reasons. A and B are runs made with --trace.
//
// A mode is D (the guide's order), F (Fastest XP) or L (Fastest XP with Live order).

const fs = require('node:fs');
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const bench = require('./lib/bench');

const ROOT = path.resolve(__dirname, '..');
const FIXTURES = path.join(ROOT, 'tests', 'fixtures', 'bench');
const BASELINE = path.join(FIXTURES, 'baseline.json');
const SNAPS = path.join(FIXTURES, 'snaps');

function args(argv) {
	const out = { _: [], set: [] };
	for (let i = 0; i < argv.length; i++) {
		const a = argv[i];
		if (!a.startsWith('--')) out._.push(a);
		else if (a === '--trace') out.trace = true;
		else if (a === '--set') out.set.push(argv[++i]);
		else out[a.slice(2)] = argv[++i];
	}
	return out;
}

// The Lua of one setting: "behavior.whileHereAim=true" -> Polestar.Set("behavior.whileHereAim", true); stub.advance(0.6)
function setLua(pair) {
	const m = /^([\w.]+)=(.*)$/.exec(pair || '');
	if (!m) throw new Error(`--set wants key=value, got "${pair}"`);
	const v = m[2];
	const lit = v === 'true' || v === 'false' || /^-?\d+(\.\d+)?$/.test(v) ? v : JSON.stringify(v);
	return `Polestar.Set(${JSON.stringify(m[1])}, ${lit}); stub.advance(0.6)`;
}

function play(o) {
	const out = o.out || path.join(require('node:os').tmpdir(), `bench-${process.pid}.jsonl`);
	fs.rmSync(out, { force: true });
	const lua = [...o.set.map(setLua), o.lua].filter(Boolean).join('\n');
	const env = {
		...process.env,
		SCENARIO_SNAPS: SNAPS,
		BENCH_OUT: path.resolve(out),
		...(o.seeds && { BENCH_SEEDS: o.seeds }),
		...(o.arms && { BENCH_ARMS: o.arms }),
		...(o.kinds && { BENCH_KINDS: o.kinds }),
		...(o.only && { BENCH_ONLY: o.only }),
		...(o.jobs && { BENCH_JOBS: o.jobs }),
		...(o.trace && { BENCH_TRACE: '1' }),
		...(lua && { BENCH_LUA: lua }),
	};
	const test = ['engine_bench::bench', '--ignored', '--exact', '--nocapture'];
	const r = o.bin
		? spawnSync(path.resolve(o.bin), test, { cwd: o.cwd ? path.resolve(o.cwd) : ROOT, env, stdio: ['ignore', 'inherit', 'inherit'] })
		: spawnSync('cargo', ['test', '--release', '-p', 'forge-addontest', '--test', 'addontest', ...test.slice(0, 1), '--', ...test.slice(1)], { cwd: path.join(ROOT, 'rust'), env, stdio: ['ignore', 'inherit', 'inherit'] });
	if (r.status !== 0) throw new Error(`the bench run failed (exit ${r.status})`);
	return out;
}

const read = (file) => bench.parse(fs.readFileSync(file, 'utf8'));

function report(baseRows, headRows, o) {
	const c = bench.compare(baseRows, headRows, { ...(o.median && { median: Number(o.median) }), ...(o.scenario && { scenario: Number(o.scenario) }) });
	console.log(c.markdown);
	if (o.md) fs.writeFileSync(o.md, c.markdown + '\n');
	return c.failures.length ? 1 : 0;
}

function main(argv) {
	const [cmd, ...rest] = argv;
	const o = args(rest);
	switch (cmd) {
		case 'run': {
			const out = play(o);
			console.log(`wrote ${out}`);
			return 0;
		}
		case 'compare': {
			if (o._.length !== 2) throw new Error('compare wants BASE and HEAD');
			return report(read(o._[0]), read(o._[1]), o);
		}
		case 'baseline': {
			const rows = o._[0] ? read(o._[0]) : read(play({ ...o, set: [] }));
			fs.mkdirSync(FIXTURES, { recursive: true });
			fs.writeFileSync(BASELINE, bench.baselineText(rows));
			console.log(`wrote ${path.relative(ROOT, BASELINE)}: ${rows.length} runs`);
			return 0;
		}
		case 'whatif': {
			if (!o.set.length && !o.lua) throw new Error('whatif wants --set key=value or --lua');
			const head = read(play(o));
			// Only what was played is compared: a narrower --only, --arms or --seeds leaves the rest of the baseline out.
			const keys = new Set(head.map(bench.keyOf));
			return report(read(BASELINE).filter((r) => keys.has(bench.keyOf(r))), head, o);
		}
		case 'diverge': {
			if (o._.length !== 2 || !o.name) throw new Error('diverge wants A, B and --name');
			const pick = (rows, arm) => rows.find((r) => r.name === o.name && String(r.seed) === String(o.seed || 1) && r.arm === arm);
			const arm = o.arm || 'F';
			const a = pick(read(o._[0]), arm);
			const b = pick(read(o._[1]), o['arm-b'] || arm);
			if (!a || !b) throw new Error(`no run of ${o.name} seed ${o.seed || 1} in both files`);
			console.log(bench.divergeText(a, b));
			return 0;
		}
		default:
			console.error(fs.readFileSync(__filename, 'utf8').split('\n').slice(2, 18).map((l) => l.replace(/^\/\/ ?/, '')).join('\n'));
			return cmd ? 2 : 0;
	}
}

if (require.main === module) {
	try {
		process.exitCode = main(process.argv.slice(2));
	} catch (e) {
		console.error(e.message);
		process.exitCode = 2;
	}
}

module.exports = { args, setLua };
