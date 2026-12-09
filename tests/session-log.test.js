'use strict';
// The session log (addon/HopHopQuest_SessionLog, loaded on demand by UI/RoutingReportSession.lua; switch fork.sessionLog):
// a whole play session's timeline and routing reports in a saved file of its own, with no name that identifies the
// player. Against the real Core, Theme, Nav and UI and the fakes of tests/lua/stub_world.lua and stub_ui.lua. The
// offline side (tools/lib/session-log.js) reads what these runs write.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');
const { parseSavedVariables, readSessions, sessionReport, timelineText } = require('../tools/lib/session-log');
const { scoreReport } = require('../tools/lib/report-score');

const FILES = ['Core/Core.xml', 'Theme/Theme.xml', 'Nav/Nav.xml', 'UI/UI.xml'];

// Serializes HopHopQuestSessionLogDB the way the client writes a saved-variables file, so the offline reader reads
// what the game would leave on disk.
const WRITE_SAVED = `
local function q(s) return string.format("%q", s):gsub("\\\\\\n", "\\\\n") end
local function write(v, indent, out)
	if type(v) == "table" then
		out[#out + 1] = "{\\n"
		local n = #v
		for i = 1, n do
			out[#out + 1] = indent .. "\\t"
			write(v[i], indent .. "\\t", out)
			out[#out + 1] = ", -- [" .. i .. "]\\n"
		end
		local keys = {}
		for k in pairs(v) do if not (type(k) == "number" and k >= 1 and k <= n and k % 1 == 0) then keys[#keys + 1] = k end end
		table.sort(keys, function(a, b) return tostring(a) < tostring(b) end)
		for _, k in ipairs(keys) do
			out[#out + 1] = indent .. "\\t[" .. (type(k) == "string" and q(k) or tostring(k)) .. "] = "
			write(v[k], indent .. "\\t", out)
			out[#out + 1] = ",\\n"
		end
		out[#out + 1] = indent .. "}"
	elseif type(v) == "string" then
		out[#out + 1] = q(v)
	else
		out[#out + 1] = tostring(v)
	end
end
function savedFile()
	local out = { "\\nHopHopQuestSessionLogDB = " }
	write(HopHopQuestSessionLogDB, "", out)
	out[#out + 1] = "\\n"
	return table.concat(out)
end
`;

function run(script, opts = {}) {
	return runAddon({
		stubs: ['stub_world.lua', 'stub_ui.lua'],
		saved: { HopHopQuest: 'HopHopQuestDB = { settings = {} }' },
		addons: [{ name: 'HopHopQuest', files: FILES }],
		before: opts.before || '',
		script: `uistub.install({ noNav = true })
stub.login()
local UI, N = HopHopQuest.UI, HopHopQuest.Nav
${WRITE_SAVED}
local function turnOn() HopHopQuest.Set("fork.sessionLog", true) end
${script}`,
	}).emitted;
}

// The settings window too (HopHopQuest_Options loads on demand), for the My features page's rows.
function runAddonPage(script) {
	return runAddon({
		stubs: ['stub_world.lua', 'stub_ui.lua'],
		saved: { HopHopQuest: 'HopHopQuestDB = { settings = {} }' },
		addons: [{ name: 'HopHopQuest', files: FILES }],
		script: `HopHopQuest.UI.LoadOptions()
uistub.install({ noNav = true })
stub.login()
${script}`,
	}).emitted;
}

test('the switch is off by default: nothing loads and nothing is kept', () => {
	const [out] = run(`
		stub.advance(700)
		emit({ on = HopHopQuest.Fork.On("sessionLog"), loaded = HopHopQuest.SessionLog ~= nil, db = HopHopQuestSessionLogDB ~= nil })`);
	assert.deepEqual(out, { on: false, loaded: false, db: false });
});

test('turned on, it loads its folder, starts a session and keeps each arrow, guide and step change on the timeline', () => {
	const [out] = run(`
		uistub.setGuide(uistub.elwynn, 3)
		turnOn()
		local SL = HopHopQuest.SessionLog
		local t = N.SetTarget(1429, 50, 50, "The Barrens")
		N.StartTrip(t, "The Barrens", "Next stop")
		stub.advance(1)
		N.EndTrip()
		stub.advance(1)
		HopHopQuest.Fire("STEP_CHANGED", 4)
		stub.advance(15)
		local s = SL.Current()
		local kinds = {}
		for _, line in ipairs(s.events) do kinds[#kinds + 1] = line:match("^%d+\\t[%d:]+\\t(%w+)\\t") end
		emit({ loaded = SL ~= nil, sessions = #HopHopQuestSessionLogDB.sessions, kinds = kinds, events = s.events,
			snapshots = #s.snapshots, why = s.snapshots[1] and s.snapshots[1].why, first = s.snapshots[1] and s.snapshots[1].text:match("^[^\\n]+") })`);
	assert.equal(out.loaded, true);
	assert.equal(out.sessions, 1);
	assert.equal(out.kinds[0], 'session');
	assert.ok(out.kinds.includes('arrow'), out.events.join('\n'));
	assert.ok(out.kinds.includes('step'), out.events.join('\n'));
	assert.ok(out.events.some((l) => l.includes('a trip: Next stop to The Barrens')), out.events.join('\n'));
	assert.equal(out.snapshots, 1, 'the first report ten seconds after the start');
	assert.equal(out.first, 'HopHopQuest routing report');
});

test('the saved file holds no character name, realm, party member, pet or alt', () => {
	const [out] = run(`
		UnitName = function(unit)
			if unit == "player" then return "Testchar" end
			if unit == "party1" then return "Partyfriend" end
			if unit == "pet" then return "Fluffy" end
		end
		HopHopQuest.DB().alts = { chars = { ["Altone-Test Realm"] = { name = "Altone", realm = "Test Realm" } } }
		uistub.setGuide(uistub.elwynn, 3)
		turnOn()
		local SL = HopHopQuest.SessionLog
		local t = N.SetTarget(1429, 50, 50, "Testchar's camp near Partyfriend")
		stub.advance(1)
		SL.Mark("Testchar saw Fluffy run off with Altone on Test Realm")
		stub.fire("PLAYER_LOGOUT")
		emit(savedFile())`);
	for (const name of ['Testchar', 'Partyfriend', 'Fluffy', 'Altone', 'Test Realm', 'TestRealm']) {
		assert.ok(!out.includes(name), `${name} is not in the file`);
	}
	assert.ok(out.includes('<character>') && out.includes('<party member>'), out.slice(0, 2000));
});

test('snapshots: one at the start, one each ten minutes, events ask with a gap, a mark takes one now, and logout takes the last', () => {
	const [out] = run(`
		uistub.setGuide(uistub.elwynn, 3)
		turnOn()
		local SL = HopHopQuest.SessionLog
		stub.advance(11)            -- the first
		HopHopQuest.Fire("GUIDE_CHANGED", "test/other")
		stub.advance(1)             -- in the gap: waits
		local inGap = #SL.Current().snapshots
		stub.advance(120)           -- the gap's end
		local afterGap = #SL.Current().snapshots
		stub.advance(600)           -- the timed one
		local timed = #SL.Current().snapshots
		SL.Mark("odd arrow")
		local marked = #SL.Current().snapshots
		SL.Mark("again")            -- within MARK_GAP: the last one holds it
		stub.inCombat = true
		SL.Ask("in a fight")
		stub.advance(200)
		local inCombat = #SL.Current().snapshots
		stub.inCombat = false
		stub.fire("PLAYER_REGEN_ENABLED")
		stub.advance(1)             -- the report is built a stage a frame
		local afterCombat = #SL.Current().snapshots
		stub.fire("PLAYER_LOGOUT")
		local s = SL.Current()
		local whys = {}
		for i, snap in ipairs(s.snapshots) do whys[i] = snap.why end
		emit({ inGap = inGap, afterGap = afterGap, timed = timed, marked = marked, inCombat = inCombat, afterCombat = afterCombat, whys = whys, ended = s.ended ~= nil })`);
	assert.equal(out.inGap, 1);
	assert.equal(out.afterGap, 2);
	assert.equal(out.timed, 3);
	assert.equal(out.marked, 4);
	assert.equal(out.inCombat, 4, 'never in combat');
	assert.equal(out.afterCombat, 5, 'the fight\'s end takes the one that waited');
	assert.equal(out.whys[out.whys.length - 1], 'logout or reload');
	assert.ok(out.whys.includes('the guide changed'));
	assert.ok(out.whys.includes('you marked this moment: odd arrow'));
	assert.ok(out.whys.includes('every 10 minutes'));
	assert.equal(out.ended, true);
});

test('a timed or event snapshot builds the report a stage a frame, never in the frame that asked; a mark takes it at once', () => {
	// The whole report cost 24 ms in one frame (the routing report of 2026-12-06): the stages run on later frames.
	const [out] = run(`
		uistub.setGuide(uistub.elwynn, 3)
		turnOn()
		local SL = HopHopQuest.SessionLog
		stub.advance(11)
		stub.advance(SL.SNAPSHOT_GAP)
		local before = #SL.Current().snapshots
		SL.Ask("an event")
		local sameFrame = #SL.Current().snapshots
		SL.Ask("a second event while one builds")
		stub.advance(1)
		local later = #SL.Current().snapshots
		local last = SL.Current().snapshots[later]
		stub.advance(SL.SNAPSHOT_GAP)
		SL.Mark("now")
		emit({ before = before, sameFrame = sameFrame, later = later, why = last.why, text = #last.text > 100, marked = #SL.Current().snapshots })`);
	assert.equal(out.sameFrame, out.before, 'nothing in the frame that asked');
	assert.equal(out.later, out.before + 1, 'one snapshot a few frames later, never two for one build');
	assert.equal(out.why, 'an event');
	assert.ok(out.text);
	assert.equal(out.marked, out.later + 1, 'a mark is taken at once');
});

test('the caps hold: lines, snapshots and the whole file stay under their limits, the first snapshot stays', () => {
	const [out] = run(`
		uistub.setGuide(uistub.elwynn, 3)
		turnOn()
		local SL = HopHopQuest.SessionLog
		SL.MAX_EVENTS, SL.MAX_SNAPSHOTS = 200, 5
		stub.advance(11)
		local first = SL.Current().snapshots[1]
		for i = 1, 1000 do SL.Event("step", "line " .. i) end
		for i = 1, 12 do stub.advance(SL.SNAPSHOT_GAP); SL.Snapshot("n" .. i) end
		local s = SL.Current()
		SL.MAX_BYTES = 40000
		for i = 1, 3 do stub.advance(SL.SNAPSHOT_GAP); SL.Snapshot("big" .. i) end
		emit({ events = #s.events, snapshots = #s.snapshots, keptFirst = s.snapshots[1] == first, dropped = s.dropped,
			bytes = SL.Bytes(), cap = SL.MAX_BYTES, last = s.events[#s.events] })`);
	assert.ok(out.events <= 200, `${out.events} lines`);
	assert.ok(out.snapshots <= 5, `${out.snapshots} snapshots`);
	assert.equal(out.keptFirst, true);
	assert.ok(out.dropped.events > 0 && out.dropped.snapshots > 0);
	assert.ok(out.bytes <= out.cap, `${out.bytes} bytes against ${out.cap}`);
});

test('a reload goes on with the same session; a new login later starts a new one', () => {
	const saved = run(`
		uistub.setGuide(uistub.elwynn, 3)
		turnOn()
		stub.advance(11)
		stub.fire("PLAYER_LOGOUT")
		emit(savedFile())`)[0];
	const db = saved.replace(/^\s*HopHopQuestSessionLogDB = /, 'return ');
	const again = (shift) => run(`
		HopHopQuestSessionLogDB = (function() ${db} end)()
		stub.epoch = stub.epoch + ${shift}
		uistub.setGuide(uistub.elwynn, 3)
		turnOn()
		emit({ sessions = #HopHopQuestSessionLogDB.sessions, last = HopHopQuestSessionLogDB.sessions[#HopHopQuestSessionLogDB.sessions].events })`)[0];
	const reload = again(30);
	assert.equal(reload.sessions, 1);
	assert.ok(reload.last.some((l) => l.includes('the game reloaded; the session goes on')), reload.last.join('\n'));
	const later = again(3600);
	assert.equal(later.sessions, 2);
});

test('the offline reader turns the saved file into a timeline and one report the scorecard reads across the whole session', () => {
	const [file] = run(`
		uistub.setGuide(uistub.elwynn, 3)
		turnOn()
		stub.advance(11)
		local a = N.SetTarget(1429, 50, 50, "Camp")
		stub.advance(5)
		local b = N.SetTarget(1429, 60, 60, "Mine")
		stub.advance(5)
		N.SetTarget(1429, 50, 50, "Camp")
		stub.advance(5)
		for i = 1, 20 do N.SetTarget(1429, 10 + i, 10, "Spot " .. i); stub.advance(3) end
		stub.fire("PLAYER_LOGOUT")
		emit(savedFile())`);
	const sessions = readSessions(file);
	assert.equal(sessions.length, 1);
	const s = sessions[0];
	assert.ok(s.events.filter((e) => e.kind === 'arrow').length >= 23, 'every change, not the last 16');
	assert.ok(s.snapshots.length >= 2);
	const text = sessionReport(s);
	const scored = scoreReport(text);
	assert.ok(scored.card.arrow.changes >= 23, `the scorecard reads the whole timeline (${scored.card.arrow.changes})`);
	assert.ok(scored.card.arrow.flips >= 1, 'Camp, Mine, Camp is a flip');
	assert.ok(timelineText(s).includes('snapshot'), 'the timeline names each snapshot');
	assert.equal(typeof parseSavedVariables(file).HopHopQuestSessionLogDB, 'object');
});

test('a flip asks for a snapshot; one still waiting at logout goes into the last one\'s reason', () => {
	const [out] = run(`
		uistub.setGuide(uistub.elwynn, 3)
		turnOn()
		stub.advance(11)
		N.SetTarget(1429, 50, 50, "Camp")
		stub.advance(5)
		N.SetTarget(1429, 60, 60, "Mine")
		stub.advance(5)
		N.SetTarget(1429, 50, 50, "Camp")
		stub.advance(5)
		stub.fire("PLAYER_LOGOUT")
		local s = HopHopQuest.SessionLog.Current()
		emit(s.snapshots[#s.snapshots].why)`);
	assert.equal(out, 'logout or reload (and the arrow turned back to a target it just left)');
});

test('/hophopquest mark notes the moment; with the switch off it says how to turn it on and keeps nothing', () => {
	const [out] = run(`
		uistub.setGuide(uistub.elwynn, 3)
		turnOn()
		stub.advance(30)
		HopHopQuest.RunCommand("mark the arrow pointed at a wall")
		local s = HopHopQuest.SessionLog.Current()
		local marks = 0
		for _, l in ipairs(s.events) do if l:find("\\tmark\\t", 1, false) then marks = marks + 1 end end
		local why = s.snapshots[#s.snapshots].why
		HopHopQuest.Set("fork.sessionLog", false)
		local before = #s.events
		HopHopQuest.RunCommand("mark again")
		HopHopQuest.Fire("STEP_CHANGED", 5)
		emit({ marks = marks, why = why, kept = #s.events - before })`);
	assert.equal(out.marks, 1);
	assert.equal(out.why, 'you marked this moment: the arrow pointed at a wall');
	assert.equal(out.kept, 0, 'nothing is kept with the switch off');
});

test('the reader reads the game\'s file syntax: comments, escapes, a backslash before a line break, keys of each kind', () => {
	const file = [
		'',
		'HopHopQuestSessionLogDB = {',
		'\t["format"] = 1,',
		'\t["sessions"] = {',
		'\t\t{',
		'\t\t\t["events"] = {',
		'\t\t\t\t"1700000000\\t10:00:00\\tstep\\tforever/x: guide step 1 to guide step 2 \\194\\183 the addon on its own", -- [1]',
		'\t\t\t},',
		'\t\t\t["snapshots"] = {',
		'\t\t\t\t{ ["at"] = 1700000010, ["clock"] = "10:00:10", ["why"] = "a \\"quoted\\" why", ["ms"] = 2.5, ["text"] = "HopHopQuest routing report\\',
		'Step changes: none since the game loaded" }, -- [1]',
		'\t\t\t},',
		'\t\t\tbuild = "abc1234", [7] = true, ["dropped"] = { ["events"] = 0, ["snapshots"] = 0 },',
		'\t\t}, -- [1]',
		'\t},',
		'}',
		'OtherDB = nil',
		'',
	].join('\n');
	const parsed = parseSavedVariables(file);
	assert.equal(parsed.OtherDB, null);
	const [s] = readSessions(file);
	assert.equal(s.build, 'abc1234');
	assert.equal(s.events[0].text, 'forever/x: guide step 1 to guide step 2 · the addon on its own');
	assert.equal(s.snapshots[0].why, 'a "quoted" why');
	assert.equal(s.snapshots[0].text, 'HopHopQuest routing report\nStep changes: none since the game loaded');
	assert.match(sessionReport(s), /^Step changes, oldest first \(the whole session\):\n {2}10:00:00 \(10 s ago\) · forever\/x/m);
});

test('the command-line tools read the saved file: the scorecard scores each session, the unpacker writes its files', () => {
	const fs = require('node:fs');
	const os = require('node:os');
	const path = require('node:path');
	const [file] = run(`
		uistub.setGuide(uistub.elwynn, 3)
		turnOn()
		stub.advance(11)
		N.SetTarget(1429, 50, 50, "Camp")
		stub.advance(5)
		stub.fire("PLAYER_LOGOUT")
		emit(savedFile())`);
	const score = require('../tools/score-report');
	const lines = [];
	assert.equal(score.main(['saved.lua'], { out: (s) => lines.push(s), read: () => file }), 0);
	assert.match(lines[0], /^Session 1 of 1 · started .* UTC · \d+ timeline lines · 2 routing reports$/);
	assert.match(lines[1], /^Scorecard [0-9a-f]{12} · build /);
	assert.ok(!lines.join('\n').includes('log full'));
	assert.throws(() => score.main(['saved.lua', '--session', '3'], { out: () => {}, read: () => file }), /no session 3/);
	const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'session-log-'));
	try {
		const unpack = require('../tools/session-log');
		const said = [];
		assert.equal(unpack.main(['saved.lua', '--out', dir], { out: (s) => said.push(s), read: () => Buffer.from(file) }), 0);
		const names = fs.readdirSync(path.join(dir, 'session-1')).sort();
		assert.deepEqual(names.filter((n) => !n.startsWith('report-')), ['timeline.txt', 'whole-session-report.txt']);
		assert.equal(names.filter((n) => n.startsWith('report-')).length, 2);
		assert.match(fs.readFileSync(path.join(dir, 'session-1', 'timeline.txt'), 'utf8'), /\barrow {4}/);
		// The rule checker reads the same file, each session as one report.
		const saved = path.join(dir, 'HopHopQuest_SessionLog.lua');
		fs.writeFileSync(saved, file);
		assert.ok([0, 1].includes(require('../tools/check-report').main([saved])));
	} finally {
		fs.rmSync(dir, { recursive: true, force: true });
	}
});

test('cost: a timeline line and a snapshot, measured in this Lua (the game\'s own numbers are in the Planner cost rows)', () => {
	const [out] = run(`
		uistub.setGuide(uistub.elwynn, 3)
		turnOn()
		local SL = HopHopQuest.SessionLog
		local t0 = os.clock()
		for i = 1, 2000 do SL.Event("step", "forever/x: guide step " .. i .. " to guide step " .. (i + 1) .. " · the addon on its own") end
		local perLine = (os.clock() - t0) / 2000 * 1000
		local spent = 0
		for i = 1, 20 do
			stub.advance(SL.SNAPSHOT_GAP)
			local t1 = os.clock()
			SL.Snapshot("measure")
			spent = spent + os.clock() - t1
		end
		local perSnap = spent / 20 * 1000
		local snaps = SL.Current().snapshots
		emit({ perLine = perLine, perSnap = perSnap, snapKB = #snaps[#snaps].text / 1024 })`);
	// Loose ceilings for a slow CI machine: a line is a few string calls, a snapshot is one routing report.
	assert.ok(out.perLine < 1, `${out.perLine} ms a line`);
	assert.ok(out.perSnap < 50, `${out.perSnap} ms a snapshot`);
	console.log(`session log cost here: ${out.perLine.toFixed(4)} ms a line, ${out.perSnap.toFixed(2)} ms and ${out.snapKB.toFixed(1)} KB a snapshot`);
});

test('the switch says what it does in the chat, and waits for Routing report when that one is off', () => {
	const [out] = run(`
		local said = {}
		local print = HopHopQuest.Print
		HopHopQuest.Print = function(...) said[#said + 1] = table.concat({ ... }, " ") end
		uistub.setGuide(uistub.elwynn, 3)
		turnOn()
		HopHopQuest.Set("fork.routingReport", false)
		local needs = HopHopQuest.Fork.Needs("sessionLog")
		HopHopQuest.SessionLog.Event("step", "kept while the report is off?")
		HopHopQuest.Set("fork.routingReport", true)
		HopHopQuest.Set("fork.sessionLog", false)
		HopHopQuest.Print = print
		local kept = false
		for _, l in ipairs(HopHopQuestSessionLogDB.sessions[1].events) do if l:find("kept while", 1, true) then kept = true end end
		emit({ said = said, needs = needs and needs.id, after = HopHopQuest.Fork.Needs("sessionLog") == nil, kept = kept })`);
	assert.match(out.said[0], /^Session log on\. The game saves it to SavedVariables\\HopHopQuest_SessionLog\.lua/);
	assert.match(out.said[1], /waits for the Routing report switch/);
	assert.match(out.said[2], /^Session log on\./);
	assert.match(out.said[3], /^Session log off\. Its file keeps what it already saved\.$/);
	assert.equal(out.needs, 'routingReport');
	assert.equal(out.after, true);
	assert.equal(out.kept, false, 'nothing is kept while Routing report is off');
});

test('the My features page greys the Session log row out while Routing report is off, and says why', () => {
	const [out] = runAddonPage(`
		local K = HopHopQuest.UI.Options.Kit
		local row
		for _, p in ipairs(K.pages) do
			for _, t in ipairs(p.tabs) do
				for _, s in ipairs(t.sections) do
					for _, c in ipairs(K.homeSettings(s)) do if c.key == "fork.sessionLog" then row = c end end
				end
			end
		end
		local on = { disabled = row.disabled(), why = row.offWhy() }
		HopHopQuest.Set("fork.routingReport", false)
		emit({ on = on, off = { disabled = row.disabled(), why = row.offWhy() }, section = row.psSection and row.psSection.name })`);
	assert.deepEqual(out.on, { disabled: false });
	assert.deepEqual(out.off, { disabled: true, why: 'Turn on Routing report first.' });
});
