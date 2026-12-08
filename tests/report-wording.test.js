'use strict';
// The words of the routing report and the My features help, kept in step with what the window and the arrow
// say now (second UI sweep, 2026-12-03): the arrow is pink at any distance, the guide switch is called
// HopHopQuest Plus guide, a guide change reads "from X to Y", and a missing distance says why.
// Against the real Core, Theme, Nav and UI and the fakes of tests/lua/stub_ui.lua.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

const FILES = ['Core/Core.xml', 'Theme/Theme.xml', 'Nav/Nav.xml', 'UI/UI.xml'];

function run(script) {
	return runAddon({
		stubs: ['stub_world.lua', 'stub_ui.lua'],
		saved: { HopHopQuest: 'HopHopQuestDB = { settings = {} }' },
		addons: [{ name: 'HopHopQuest', files: FILES }],
		script: `uistub.install({ noNav = true })
stub.login()
local UI, N = HopHopQuest.UI, HopHopQuest.Nav
local function report() return table.concat(UI.RoutingReport.Lines(), "\\n") end
${script}`,
	}).emitted;
}

const lineWith = (text, needle) => text.split('\n').find((l) => l.includes(needle));

test('the help of "Say on screen why the arrow leaves the guide" matches the arrow: pink at any distance', () => {
	const [out] = run(`emit({ help = HopHopQuest.Fork.List()[1] and (function()
		for _, s in ipairs(HopHopQuest.Fork.List()) do if s.id == "onTheWayToast" then return s.help end end
	end)() })`);
	assert.ok(out.help, 'the switch is registered');
	assert.ok(!/far colou?r/i.test(out.help), out.help);
	assert.ok(/pink at any distance/.test(out.help), out.help);
	assert.ok(/arrow color of your own/.test(out.help), 'a color the player picked keeps the body: ' + out.help);
});

test('the guide switch is named as the My features page names it, HopHopQuest Plus guide', () => {
	const [out] = run(`
		uistub.setGuide(uistub.elwynn, 3)
		local label
		for _, s in ipairs(HopHopQuest.Fork.List()) do if s.id == "guideOrder" then label = s.label end end
		emit({ label = label, text = report() })`);
	assert.equal(out.label, 'HopHopQuest Plus guide');
	assert.ok(lineWith(out.text, 'HopHopQuest Plus guide: '), out.text);
	assert.ok(!out.text.includes('Improved guide order'), out.text);
});

test('a guide change reads "from X to Y", also when there was no guide before', () => {
	const [out] = run(`
		uistub.setGuide(uistub.elwynn, 3)
		HopHopQuest.Fire("GUIDE_CHANGED", "lookup/pickup/ruins-of-lordaeron")
		emit({ text = report(), describe = HopHopQuest.GuideLog.Describe(HopHopQuest.GuideLog.Entries()[1]) })`);
	assert.ok(/from no guide to forever\/alliance\/human\/01-elwynn-forest/.test(out.text), out.text);
	assert.ok(/from forever\/alliance\/human\/01-elwynn-forest to lookup\/pickup\/ruins-of-lordaeron/.test(out.text), out.text);
	assert.ok(/^from /.test(out.describe), out.describe);
});

test('a target with no straight distance says why: no position, or another continent', () => {
	const [out] = run(`
		uistub.setGuide(uistub.elwynn, 3)
		local C = HopHopQuest.Compat
		local F = UI.ReportFormat
		C.GetPlayerWorldPosition = function() return nil end
		local noPos = F.away(1429, 50, 50)
		C.GetPlayerWorldPosition = function() return 0, 100, 100 end
		C.MapToWorld = function() return 1, 200, 200 end
		local other = F.away(1429, 50, 50)
		C.MapToWorld = function() return 0, 130, 140 end
		local near = F.away(1429, 50, 50)
		emit({ noPos = noPos, other = other, near = near })`);
	assert.ok(out.noPos.startsWith('no position'), out.noPos);
	assert.ok(out.other.startsWith('another continent'), out.other);
	assert.ok(out.near.startsWith('50 yd straight'), out.near);
	assert.ok(!(out.noPos + out.other).includes(' or '), 'no more "another continent or no position"');
});

test('the Course line says what its two switches mean', () => {
	const [out] = run(`uistub.setGuide(uistub.elwynn, 3)\nemit({ text = report() })`);
	const line = lineWith(out.text, 'Course: log ');
	if (line) assert.ok(/claims (on|off) \(one planner at a time holds the arrow\)/.test(line), line);
});

test('chain 4 and the arrow log name a line the arrow took as On the way, and the report tool reads both names', () => {
	const [out] = run(`
		uistub.setGuide(uistub.elwynn, 3)
		HopHopQuest.Engine.RoutingState = function()
			return { reorder = { on = false, live = 3, take = 20, switch = 30, release = 5 },
				aim = { on = true, limit = 15, trigger = 3, release = 1.5, margin = 1.3, free = 3 }, arrowFrom = "auto" }
		end
		emit({ text = report(), source = N.ArrowLog.Describe({ label = "Kobold Vermin", map = 1429, x = 50, y = 50 }).text })`);
	assert.ok(lineWith(out.text, 'Arrow chain 4, an On the way line the arrow took'), out.text);
	assert.ok(!out.text.includes('an objective the arrow took'), out.text);
	const { classifyKind } = require('../tools/lib/routing-report');
	assert.equal(classifyKind(out.source), 'objective', out.source);
	assert.equal(classifyKind('an objective the arrow took by itself (Take nearby objectives)'), 'objective', 'reports of older builds');
});
