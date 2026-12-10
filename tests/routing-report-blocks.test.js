'use strict';
// The routing report as one tagged log (addon/HopHopQuest/UI/RoutingReport.lua, RR.Block): every part sits between a
// "[begin <tag>]" and an "[end <tag>]" line, and the debug outputs of other commands (UI/RoutingReportDebug.lua: party
// debug, the perf probe, the login times, the memory count) are blocks of it, with the names kept out. The reader
// (tools/lib/routing-report.js) cuts the blocks back out. Against the whole addon and the fakes of stub_world.lua and
// stub_party.lua.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');
const { parseReport, reportLines, reportBlocks } = require('../tools/lib/routing-report');
const { sessionReport } = require('../tools/lib/session-log');

// Logged in on a one-step guide, Ana Smith (a surname, as Forever's characters have) in the party and heard.
const run = (script) => runAddon({
	stubs: ['stub_world.lua', 'stub_party.lua'],
	addons: ['HopHopQuest'],
	script: `
HopHopQuest.RegisterPack({ addon = "HopHopQuest_Test", id = "test", format = 1, title = "Test", author = "Test", version = "1", license = "MIT" })
HopHopQuest.RegisterGuide({ id = "test/north", pack = "test", title = "Northshire", minLevel = 1, maxLevel = 10, steps = {
	{ title = "Deputy", goals = { { t = "accept", quest = 783, title = "A Threat Within" } } },
} })
stub.world.addMap(1429, { name = "Elwynn Forest", c = 1415, left = 1535.4166, right = -1941.6666, top = 1300.0, bottom = -1060.4166 })
stub.world.moveTo(1429, 48.5, 42.5)
stub.login()
stub.advance(0.5)
HopHopQuest.Engine.SetGuide("test/north")
stub.advance(0.5)
local p, RR = stub.party, HopHopQuest.UI.RoutingReport
p.join("Ana", nil, "Smith")
stub.advance(1)
p.receive("Ana Smith-TestRealm", "1Y|0.3.6")
stub.advance(1)
${script}`,
}).emitted;

// The tags of a report's lines, in order, checked to pair up and never nest. -> [tag, ...]
function tagsOf(lines) {
	const out = [];
	let open = null;
	lines.forEach((line, i) => {
		const m = /^\[(begin|end) ([a-z0-9-]+)\]$/.exec(line);
		if (!m) {
			if (i > 1) assert.ok(open, `line ${i + 1} is outside every block: ${line}`);
			return;
		}
		if (m[1] === 'begin') {
			assert.equal(open, null, `[begin ${m[2]}] inside ${open}`);
			open = m[2];
			out.push(open);
		} else {
			assert.equal(m[2], open, `[end ${m[2]}] closes ${open}`);
			open = null;
		}
	});
	assert.equal(open, null, 'the last block is closed');
	return out;
}

test('every line of the report sits in one tagged block, each tag once, with the debug outputs below the details', () => {
	const [text] = run('emit(RR.Text({ hand = true }))');
	const lines = text.split('\n');
	assert.equal(lines[0], 'HopHopQuest routing report');
	assert.match(lines[1], /^Format: tagged blocks/);
	const tags = tagsOf(lines);
	assert.equal(new Set(tags).size, tags.length, `a tag comes twice: ${tags.join(' ')}`);
	for (const tag of ['settings', 'details', 'party', 'perf', 'login', 'log']) assert.ok(tags.includes(tag), `${tag} in ${tags.join(' ')}`);
	assert.ok(tags.indexOf('details') < tags.indexOf('party'), 'the debug outputs come after the details');
	assert.equal(tags[tags.length - 1], 'log', 'the debug log is last');
	const blocks = reportBlocks(lines);
	assert.ok(blocks.party.some((l) => /prefix HopHopQuest registered/.test(l)), blocks.party.join('\n'));
	assert.ok(blocks.party.some((l) => /^party1 <party member>: in roster true/.test(l)), blocks.party.join('\n'));
	assert.match(blocks.perf[0], /^Perf probe: not run this session/);
	assert.ok(!blocks.details.some((l) => l.includes('!PSR1!')), 'the packed settings line is for the Discord bot');
	// The names never leave, in the party block or anywhere else.
	for (const name of ['Ana', 'Smith', 'TestRealm']) assert.ok(!new RegExp(`\\b${name}\\b`).test(text), `${name} in the report`);
});

test('the memory block is only in the report the player opens, not in a session log snapshot', () => {
	const [hand, snapshot] = run(`
		emit(table.concat(RR.Lines({ hand = true }), "\\n"))
		emit(table.concat(RR.Lines(), "\\n"))`);
	assert.ok(reportBlocks(hand.split('\n')).memory, hand);
	assert.match(reportBlocks(hand.split('\n')).memory[0], /^Memory: all of HopHopQuest [\d.]+ MB/);
	assert.equal(reportBlocks(snapshot.split('\n')).memory, undefined, 'a snapshot does not walk the heap');
	assert.ok(reportBlocks(snapshot.split('\n')).party, 'the rest of the debug outputs are in a snapshot too');
});

test('the report spread over frames carries the same blocks', () => {
	const [out] = run(`
		local got
		RR.LinesSpread(function(lines) got = lines end)
		stub.advance(1)
		emit(got and table.concat(got, "\\n") or "none")`);
	const tags = tagsOf(out.split('\n'));
	for (const tag of ['routing', 'settings', 'details', 'party', 'log']) assert.ok(tags.includes(tag), `${tag} in ${tags.join(' ')}`);
});

test('a name that is also a tag never breaks a tag line, and a failing section stays inside its block', () => {
	const out = run(`
		RR.AddSection("broken", function() error("boom") end, "debug")
		emit(RR.Scrub("[begin arrow]\\nArrow went to Ana\\n[end arrow]", { { "arrow", "<character>" }, { "ana", "<party member>" } }))
		emit(table.concat(RR.Lines(), "\\n"))`);
	assert.equal(out[0], '[begin arrow]\n<character> went to <party member>\n[end arrow]');
	const blocks = reportBlocks(out[1].split('\n'));
	assert.match(blocks.broken[0], /^Section broken failed: .*boom/);
	assert.ok(blocks.log || blocks.details, 'the rest still print');
});

test('tags are lower-case words joined by "-"', () => {
	const [out] = run(`emit({ RR.Tag("next stop"), RR.Tag("liveOrder"), RR.Tag("Autopilot ignores"), RR.Tag("Course") })`);
	assert.deepEqual(out, ['next-stop', 'live-order', 'autopilot-ignores', 'course']);
});

test('the reader cuts a tagged report out of a pasted message and reads its blocks', () => {
	const pasted = [
		'here is my report:',
		'HopHopQuest routing report',
		'Format: tagged blocks, each from [begin <tag>] to [end <tag>]',
		'[begin details]',
		'Guide: Northshire (test/north)',
		'[end details]',
		'[begin log]',
		'Log: the last 1 debug lines, oldest first, each with its clock time',
		'> 12:00:01 something',
		'[end log]',
		'[begin party]',
		'grouped true',
		'[end party]',
		'thanks!',
	].join('\n');
	const lines = reportLines(pasted);
	assert.equal(lines[0], 'HopHopQuest routing report');
	assert.equal(lines[lines.length - 1], '[end party]', 'the words after the report are dropped');
	const r = parseReport(pasted);
	assert.deepEqual(r.blocks.party, ['grouped true']);
	assert.equal(r.guide.key, 'test/north');
	assert.equal(r.blocks.log.length, 2);
});

test('a session report adds a change block the snapshot lacks as a tagged block of its own', () => {
	const text = ['HopHopQuest routing report', 'Format: x', '[begin details]', 'Guide: G (g/1)', '[end details]'].join('\n');
	const out = sessionReport({ snapshots: [{ at: 100, text }], events: [{ wall: 90, time: '12:00:00', kind: 'arrow', text: 'an objective' }], dropped: { events: 0 } });
	const lines = reportLines(out);
	assert.ok(lines.includes('[begin arrow-changes]'), out);
	assert.ok(reportBlocks(lines)['arrow-changes'][0].startsWith('Arrow changes, oldest first'), out);
});
