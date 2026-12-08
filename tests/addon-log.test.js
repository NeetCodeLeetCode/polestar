'use strict';
// The addon log (addon/HopHopQuest/Core/AddonLog.lua): how the addon meets other addons, noted as states through one door,
// its report block (UI/RoutingReportAddons.lua) and its session log lines. The source scan keeps the door single and every
// bridge reporting through it.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { runAddon } = require('./helpers/lua');
const { findLua } = require('../tools/lib/lua');

const ADDON = path.join(__dirname, '..', 'addon');
const DOOR = path.join('HopHopQuest', 'Core', 'AddonLog.lua');

// The files that touch another addon's code or state. Each one must report through the door; a new bridge goes in this list.
const BRIDGES = [
	'HopHopQuest/Nav/Bridges.lua', // TomTom, Waypoint UI
	'HopHopQuest/Nav/Handoff.lua', // Shortest Path Forever
	'HopHopQuest/Nav/Journey.lua', // the TomTom stand-in, /way
	'HopHopQuest/Core/Automation.lua', // Spoken Quests
	'HopHopQuest/Core/OtherAutomation.lua', // Leatrix Plus
	'HopHopQuest/UI/QuestieTurnIns.lua', // Questie
	'HopHopQuest/Core/BagSlots.lua', // Baganator, BagSmith
	'HopHopQuest/Theme/Theme.lua', // EllesmereUI, ErgoBars
	'HopHopQuest/Quests/PlateRange.lua', // the nameplate CVars
];

function luaFiles(dir) {
	const out = [];
	for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
		const p = path.join(dir, e.name);
		if (e.isDirectory()) out.push(...luaFiles(p));
		else if (e.name.endsWith('.lua')) out.push(p);
	}
	return out;
}

const code = (line) => line.replace(/--.*$/, '');

test('only Core/AddonLog.lua writes the addon log: no other file fires its event or keeps a list of its own', () => {
	const found = [];
	for (const file of luaFiles(ADDON)) {
		const rel = path.relative(ADDON, file);
		if (rel === DOOR) continue;
		fs.readFileSync(file, 'utf8').split('\n').forEach((line, i) => {
			if (/ROUTING_LOGGED["']?\s*,\s*["']addon["']/.test(code(line))) found.push(`${rel}:${i + 1}: ${line.trim()}`);
		});
	}
	assert.deepEqual(found, [], 'note a state with ns.AddonLog.Note(addon, topic, text) instead');
});

test('every bridge file reports through the door, and calls into another addon with AddonLog.Call, not a bare pcall', () => {
	const missing = [];
	const bare = [];
	for (const rel of BRIDGES) {
		const text = fs.readFileSync(path.join(ADDON, rel), 'utf8');
		if (!/AddonLog\.(Note|Call)/.test(text)) missing.push(rel);
		text.split('\n').forEach((line, i) => {
			const c = code(line);
			// A bare pcall on the other addon's own API: its table, its module or its slash command.
			if (/\bpcall\(\s*(A\.(Active|CurrentStop|Cancel|Journey|Subscribe|Navigate|NavigateRoute)|QuestieLoader\.|EllesmereUI\.|ErgoBarsLooks\.|S\.OnLooksChanged|API\.RegisterCornerWidget|API\.RequestItemButtonsRefresh)/.test(c)) {
				bare.push(`${rel}:${i + 1}: ${line.trim()}`);
			}
		});
	}
	assert.deepEqual(missing, [], 'a bridge file stopped reporting');
	assert.deepEqual(bare, [], 'call it through ns.AddonLog.Call(addon, topic, fn, ...)');
});

test('the scan sees a copy', () => {
	assert.ok(/ROUTING_LOGGED["']?\s*,\s*["']addon["']/.test(code('ns.Fire("ROUTING_LOGGED", "addon", e)')));
	assert.ok(!/ROUTING_LOGGED["']?\s*,\s*["']addon["']/.test(code('-- ns.Fire("ROUTING_LOGGED", "addon", e)')));
});

const skip = (() => {
	try {
		findLua();
		return false;
	} catch {
		return 'no Lua 5.1';
	}
})();

function core(script) {
	return runAddon({
		stubs: ['stub_world.lua'],
		addons: [{ name: 'HopHopQuest', files: ['Core/Core.xml'] }],
		script: `stub.login()
local AL = HopHopQuest.AddonLog
${script}`,
	}).emitted;
}

test('a state is written once; the same words again change nothing, new words write a line', { skip }, () => {
	const [out] = core(`
		local fired = 0
		HopHopQuest.On("ROUTING_LOGGED", function(kind) if kind == "addon" then fired = fired + 1 end end)
		local a = AL.Note("TomTom", "waypoint", "mirrors the target")
		local b = AL.Note("TomTom", "waypoint", "mirrors the target")
		local c = AL.Note("TomTom", "waypoint", "leaves it alone")
		local d = AL.Note("TomTom", "waypoint", "leaves it alone", true)
		local list = AL.Entries()
		emit({ a = a ~= nil, b = b ~= nil, c = c ~= nil, d = d ~= nil, fired = fired, n = #list, repeats = AL.States()[1].repeats, last = list[#list].text, wall = list[1].wall ~= nil })`);
	assert.deepEqual(out, { a: true, b: false, c: true, d: true, fired: 3, n: 3, repeats: 1, last: 'leaves it alone', wall: true });
});

test('Call gives the results, and a failure is one problem line that never stops the caller', { skip }, () => {
	const [out] = core(`
		local ok, x, y = AL.Call("Questie", "tracker", function(a, b) return a + b, "two" end, 1, 2)
		local boom = function() error("boom in Questie's tracker") end
		local bad = { AL.Call("Questie", "tracker", boom) }
		local again = { AL.Call("Questie", "tracker", boom) }
		local none = { AL.Call("Questie", "other", nil) }
		local s
		for _, st in ipairs(AL.States()) do if st.topic == "tracker" then s = st end end
		emit({ ok = ok, x = x, y = y, bad = bad[1], again = again[1], none = none[1], text = s.text, repeats = s.repeats, n = #AL.Entries() })`);
	assert.equal(out.ok, true);
	assert.equal(out.x, 3);
	assert.equal(out.y, 'two');
	assert.equal(out.bad, false);
	assert.equal(out.again, false);
	assert.equal(out.none, false);
	assert.match(out.text, /^call failed: .*boom in Questie's tracker$/);
	assert.equal(out.repeats, 2);
	assert.equal(out.n, 2, 'the same failure twice is one line, the other topic a second');
});

test('a topic that changes over and over writes one line that says so, and the state keeps the latest', { skip }, () => {
	const [out] = core(`
		for i = 1, 20 do AL.Note("SomeAddon", "pin", "state " .. i) end
		local list = AL.Entries()
		local s = AL.States()[1]
		stub.advance(AL.FLAP_SECS + 1)
		AL.Note("SomeAddon", "pin", "quiet again")
		emit({ n = #list, held = list[#list].text, problem = list[#list].problem, state = s.text, after = #AL.Entries() })`);
	assert.equal(out.n, 7, 'six lines, then one that says the rest is held back');
	assert.match(out.held, /changes more than 6 times in 60 s/);
	assert.equal(out.problem, true);
	assert.equal(out.state, 'state 20');
	assert.equal(out.after, 8);
});

test('the answer of Compat.AddOnPresent is noted when it changes, not on each ask', { skip }, () => {
	const [out] = core(`
		local P = HopHopQuest.Compat.AddOnPresent
		P("NoSuchAddon")
		P("NoSuchAddon")
		stub.addonsLoaded.TomTom = true
		P("TomTom")
		P("TomTom")
		local texts = {}
		for _, e in ipairs(AL.Entries()) do texts[#texts + 1] = e.addon .. "|" .. e.topic .. "|" .. e.text end
		emit(texts)`);
	assert.ok(out.includes('NoSuchAddon|installed|not installed, or turned off'), out.join('\n'));
	assert.ok(out.includes('TomTom|installed|installed and enabled'), out.join('\n'));
	assert.equal(out.filter((t) => t.startsWith('NoSuchAddon')).length, 1);
	assert.equal(out.filter((t) => t.startsWith('TomTom')).length, 1);
});

test('a call the game blocks is noted for any addon, with who owns it', { skip }, () => {
	const [out] = core(`
		stub.fire("ADDON_ACTION_BLOCKED", "HopHopQuest", "UseAction()")
		stub.fire("ADDON_ACTION_FORBIDDEN", "OtherAddon", "CastSpellByName()")
		stub.fire("ADDON_ACTION_FORBIDDEN", "OtherAddon", "CastSpellByName()")
		local rows = {}
		for _, s in ipairs(AL.States()) do rows[#rows + 1] = s.addon .. "|" .. tostring(s.problem) .. "|" .. s.text .. "|" .. s.repeats end
		emit(rows)`);
	assert.deepEqual(out, [
		'HopHopQuest|true|the game blocked UseAction() (ours)|1',
		'OtherAddon|true|the game blocked CastSpellByName() (not ours)|2',
	]);
});

test('the switch off writes nothing', { skip }, () => {
	const [out] = core(`
		HopHopQuest.Set("fork.addonLog", false)
		local a = AL.Note("TomTom", "waypoint", "mirrors the target")
		local ok = AL.Call("TomTom", "waypoint", function() return 1 end)
		emit({ a = a == nil, n = #AL.Entries(), ok = ok })`);
	assert.deepEqual(out, { a: true, n: 0, ok: true });
});

function withUI(script) {
	return runAddon({
		stubs: ['stub_world.lua', 'stub_ui.lua'],
		saved: { HopHopQuest: 'HopHopQuestDB = { settings = {} }' },
		addons: [{ name: 'HopHopQuest', files: ['Core/Core.xml', 'Theme/Theme.xml', 'Nav/Nav.xml', 'UI/UI.xml'] }],
		script: `uistub.install({ noNav = true })
stub.login()
local AL, RR = HopHopQuest.AddonLog, HopHopQuest.UI.RoutingReport
${script}`,
	}).emitted;
}

test('the routing report lists the addons it looked for, the latest state of each (problems first) and the lines', { skip }, () => {
	const [out] = withUI(`
		AL.Clear()
		AL.Present("TomTom", true)
		AL.Present("Pawn", false)
		AL.Note("TomTom", "waypoint", "mirrors the target")
		AL.Note("Questie", "tracker captions", "call failed: bad argument", true)
		local lines = RR.Lines()
		local from
		for i, l in ipairs(lines) do if l:find("^Other addons:") then from = i break end end
		local block = {}
		for i = from, math.min(#lines, from + 12) do block[#block + 1] = lines[i] end
		emit(block)`);
	assert.match(out[0], /^Other addons: 4 lines · 2 addons met · 1 problem$/);
	assert.match(out[1], /^ {2}Looked for: Pawn not installed, or turned off, TomTom installed and enabled$/);
	assert.equal(out[2], '  Latest state of each:');
	assert.match(out[3], /^ {4}Questie · tracker captions · PROBLEM · call failed: bad argument$/);
	assert.match(out[4], /^ {4}TomTom · waypoint · mirrors the target$/);
	assert.match(out[5], /^ {2}Lines, oldest first \(all kept\):$/);
	assert.match(out[6], /· TomTom · installed · installed and enabled$/);
});

test('Clear routing report forgets the addon lines', { skip }, () => {
	const [out] = withUI(`
		AL.Note("TomTom", "waypoint", "mirrors the target")
		RR.Clear()
		emit({ n = #AL.Entries(), states = #AL.States() })`);
	assert.deepEqual(out, { n: 0, states: 0 });
});

test('the session log keeps each line, and a new session first writes what was noted at the login', { skip }, () => {
	const [out] = runAddon({
		stubs: ['stub_world.lua', 'stub_ui.lua'],
		saved: { HopHopQuest: 'HopHopQuestDB = { settings = {} }' },
		addons: [{ name: 'HopHopQuest', files: ['Core/Core.xml', 'Theme/Theme.xml', 'Nav/Nav.xml', 'UI/UI.xml'] }],
		script: `uistub.install({ noNav = true })
stub.login()
local AL = HopHopQuest.AddonLog
AL.Note("TomTom", "waypoint", "mirrors the target")
HopHopQuest.Set("fork.sessionLog", true)
local SL = HopHopQuest.SessionLog
AL.Note("Questie", "tracker captions", "call failed: bad argument", true)
local rows = {}
for _, line in ipairs(SL.Current().events) do
	local kind, text = line:match("^%d+\\t[%d:]+\\t(%w+)\\t(.*)$")
	if kind == "addon" then rows[#rows + 1] = text end
end
emit(rows)`,
	}).emitted;
	assert.ok(out.some((t) => /^TomTom · waypoint · mirrors the target \(noted before the log began\)$/.test(t)), out.join('\n'));
	assert.ok(out.includes('Questie · tracker captions · PROBLEM · call failed: bad argument'), out.join('\n'));
});

function bridges(script) {
	return runAddon({
		stubs: ['stub_world.lua', 'stub_ui.lua'],
		saved: { HopHopQuest: 'HopHopQuestDB = { settings = {} }' },
		addons: [{ name: 'HopHopQuest', files: ['Core/Core.xml', 'Theme/Theme.xml', 'Nav/Nav.xml', 'UI/UI.xml'] }],
		script: `uistub.install({ noNav = true })
stub.login()
local AL = HopHopQuest.AddonLog
local function state(addon, topic)
	for _, s in ipairs(AL.States()) do if s.addon == addon and s.topic == topic then return s.text .. (s.problem and " [problem]" or "") end end
end
${script}`,
	}).emitted;
}

test('Spoken Quests: the wait is noted, or that it is turned off', { skip }, () => {
	const [out] = bridges(`
		stub.addonsLoaded.Spoken_Quests = true
		local on = HopHopQuest.Automation.Delay()
		local a = state("Spoken_Quests", "quest delay")
		HopHopQuest.Set("behavior.spokenDelay", false)
		local off = HopHopQuest.Automation.Delay()
		emit({ on = on, a = a, off = off, b = state("Spoken_Quests", "quest delay") })`);
	assert.equal(out.on, 0.2);
	assert.match(out.a, /^installed: each automatic quest action waits 0\.2 s/);
	assert.equal(out.off, undefined);
	assert.match(out.b, /^installed, and the wait is turned off/);
});

test('Leatrix Plus: its quest automation state is noted whether on or off', { skip }, () => {
	const [out] = bridges(`
		stub.addonsLoaded.Leatrix_Plus = true
		LeaPlusDB = { AutomateQuests = "Off" }
		local OA = HopHopQuest.OtherAutomation
		OA.List()
		local off = state("Leatrix_Plus", "quest automation")
		LeaPlusDB.AutomateQuests = "On"
		OA.List()
		emit({ off = off, on = state("Leatrix_Plus", "quest automation") })`);
	assert.equal(out.off, 'its quest automation is off');
	assert.match(out.on, /^its quest automation is on: it accepts and turns in quests beside this addon's own/);
});

test('Shortest Path Forever: installed with the hand-off on but no API reads as a problem', { skip }, () => {
	const [out] = bridges(`
		stub.addonsLoaded.ShortestPathForever = true
		HopHopQuest.Set("nav.spfHandoff", true)
		emit({ s = state("ShortestPathForever", "hand-off") })`);
	assert.match(out.s, /^the hand-off is on, but its API is missing or not version 1 or 2.* \[problem\]$/);
});

test('TomTom: the mirror says when TomTom is the stand-in, and a failing AddWaypoint is one problem line', { skip }, () => {
	const [out] = bridges(`
		local N = HopHopQuest.Nav
		N.SetTarget(1429, 50, 50, "The Barrens")
		local standIn = state("TomTom", "bridge") or state("TomTom", "stand-in")
		stub.addonsLoaded.TomTom = true
		local calls = 0
		TomTom = { AddWaypoint = function() calls = calls + 1 error("TomTom broke") end, RemoveWaypoint = function() end }
		HopHopQuest.Set("nav.tomtom", true)
		N.SetTarget(1429, 52, 50, "The Barrens")
		emit({ standIn = standIn, calls = calls, s = state("TomTom", "waypoint") })`);
	assert.ok(!out.standIn || /stand-in|not installed/.test(out.standIn), String(out.standIn));
	assert.ok(out.calls >= 1, 'AddWaypoint was called');
	assert.match(out.s, /^call failed: .*TomTom broke \[problem\]$/);
});
