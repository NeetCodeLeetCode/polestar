'use strict';
// The My features page tags each row whose switch starts off ("Off by default"). The tag comes from
// Fork.StartsOff, the default of the switch's own setting, so no row is listed by hand.
// Against the real addon's modules and the fakes of tests/lua/stub_ui.lua.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

const ALL = ['Core/Core.xml', 'Theme/Theme.xml', 'Nav/Nav.xml', 'Quests/Quests.xml', 'Gear/Gear.xml', 'Maps/Maps.xml',
	'QoL/QoL.xml', 'Lookup/Lookup.xml', 'Dungeons/Dungeons.xml', 'UI/UI.xml', 'Rares/Rares.xml', 'Alts/Alts.xml'];

// The page's rows: for each switch, whether it starts off and the tag its row wears.
const SCRIPT = `HopHopQuest.UI.LoadOptions()
	uistub.install()
	stub.login()
	local O = HopHopQuest.UI.Options
	local K = O.Kit
	%PRE%
	HopHopQuest.UI.ShowOptions("myfeatures")
	local byKey = {}
	for c, w in pairs(O.view.cache) do
		if c.key then byKey[c.key] = w end
	end
	local rows = {}
	for _, s in ipairs(HopHopQuest.Fork.List()) do
		local w = byKey[s.path]
		local tag = w and rawget(w, "psAfter")
		rows[#rows + 1] = { id = s.id, startsOff = HopHopQuest.Fork.StartsOff(s.id), on = HopHopQuest.Fork.On(s.id),
			row = w ~= nil, tag = tag and tag.Text:GetText() or false }
	end
	emit({ rows = rows })`;

function page(pre = '') {
	return runAddon({
		stubs: ['stub_world.lua', 'stub_ui.lua'],
		saved: { HopHopQuest: 'HopHopQuestDB = { settings = {} }' },
		addons: [{ name: 'HopHopQuest', files: ALL }],
		script: SCRIPT.replace('%PRE%', pre),
	}).emitted[0].rows;
}

test('a row wears the tag exactly when its switch starts off', () => {
	const rows = page();
	assert.ok(rows.length > 30, 'the page lists the switches');
	const shown = rows.filter((r) => r.row);
	assert.ok(shown.length > 30, `the page built its rows (${shown.length})`);
	for (const r of shown) {
		assert.equal(r.tag, r.startsOff ? 'Off by default' : false, r.id);
	}
	const tagged = shown.filter((r) => r.tag).map((r) => r.id).sort();
	for (const id of ['liveOrder', 'sessionLog', 'killPing']) assert.ok(tagged.includes(id), id);
	for (const id of ['routePicks', 'killMark', 'guideOrder']) assert.ok(!tagged.includes(id), id);
});

test('turning a switch on keeps its tag: the tag names the default, not the state', () => {
	const rows = page('HopHopQuest.Set("fork.liveOrder", true); HopHopQuest.Set("fork.killMark", false)');
	const by = Object.fromEntries(rows.map((r) => [r.id, r]));
	assert.equal(by.liveOrder.on, true);
	assert.equal(by.liveOrder.tag, 'Off by default');
	assert.equal(by.killMark.on, false);
	assert.equal(by.killMark.tag, false);
});
