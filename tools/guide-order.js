#!/usr/bin/env node
'use strict';
// The guide order tool: finds the runs of plain steps in the compiled leveling guides whose written order walks farther
// than an order that keeps every quest rule, checks each candidate for every race and class, and writes the Lua data
// the addon's order overlay reads (Core/GuideOrder.lua). It needs no data/forever and no game client.
//
//   node tools/guide-order.js [--guide TEXT] [--all] [--lua FILE] [--md FILE] [--json FILE]
//
// Only the guides the scenario simulator showed faster are written (tools/lib/guide-order/sim-verdicts.json), plus the
// step moves of tools/guide-order-sweep.js that it proved (moves-verdicts.json); --all writes every guide with a candidate.
//
// With no output option it prints the report. The overlay is the fork's: Forge's guides stay as written.

const fs = require('node:fs');
const { parseArgs } = require('./lib/cli');
const { loadCompiled } = require('./lib/guide-audit/compiled');
const { loadRef } = require('./lib/guide-audit/refdata');
const { analyse } = require('./lib/guide-order');
const { shipped } = require('./lib/guide-order/verdicts');
const { lua, markdown } = require('./lib/guide-order/render');

const USAGE = 'usage: node tools/guide-order.js [--guide TEXT] [--all] [--lua FILE] [--md FILE] [--json FILE]';

function main(argv) {
	const { opts, error } = parseArgs(argv, { flags: ['--all'], options: ['--guide', '--lua', '--md', '--json'] });
	if (error) throw new Error(error);
	if (opts.help) return console.log(USAGE);
	const guides = loadCompiled();
	const result = analyse({
		guides,
		ref: loadRef(),
		only: opts.guide ? (g) => g.id.includes(opts.guide) : null,
	});
	if (!opts.all) shipped(result, guides);
	if (opts.lua) fs.writeFileSync(opts.lua, lua(result));
	if (opts.json) fs.writeFileSync(opts.json, `${JSON.stringify(result, null, '\t')}\n`);
	if (opts.md) fs.writeFileSync(opts.md, markdown(result));
	if (!opts.lua && !opts.json && !opts.md) process.stdout.write(markdown(result));
}

if (require.main === module) {
	try { main(process.argv.slice(2)); } catch (e) { console.error(e.message); console.error(USAGE); process.exit(2); }
}
module.exports = { main };
