'use strict';
// Fastest XP (addon/Polestar/Core/FastestXP.lua) writes settings other modules own, by key. When the maintainer
// renames or removes one of them, this test names it, so the fix is one line in FX.LEVERS.
// Against the real addon's modules and the fakes of tests/lua/stub_ui.lua.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

const ALL = ['Core/Core.xml', 'Theme/Theme.xml', 'Nav/Nav.xml', 'Quests/Quests.xml', 'Gear/Gear.xml', 'Maps/Maps.xml',
	'QoL/QoL.xml', 'Lookup/Lookup.xml', 'Dungeons/Dungeons.xml', 'UI/UI.xml', 'Rares/Rares.xml', 'Alts/Alts.xml'];

// An empty Lua table reads back as {}.
const list = (v) => (Array.isArray(v) ? v : Object.values(v || {}));

let cached;
function survey() {
	if (cached) return cached;
	cached = runAddon({
		stubs: ['stub_world.lua', 'stub_ui.lua'],
		saved: { Polestar: 'PolestarDB = { settings = {} }' },
		addons: [{ name: 'Polestar', files: ALL }],
		script: `uistub.install()
			stub.login()
			local FX = Polestar.FastestXP
			local missing, wrongType, repeated, seen = {}, {}, {}, {}
			for _, lv in ipairs(FX.LEVERS) do
				local default = Polestar.GetBaseDefault(lv.key)
				if default == nil then missing[#missing + 1] = lv.key
				elseif type(default) ~= type(lv.value) then wrongType[#wrongType + 1] = lv.key end
				if seen[lv.key] then repeated[#repeated + 1] = lv.key end
				seen[lv.key] = true
			end
			local values = 0
			for _ in pairs(FX.Values()) do values = values + 1 end
			emit({ levers = #FX.LEVERS, values = values, missing = missing, wrongType = wrongType, repeated = repeated,
				row = Polestar.UI.QuickSettings.ROWS[1].key, picked = Polestar.UI.QuickSettings.ROWS[2].key, button = Polestar.UI.QuickSettings.ROWS[3].id })`,
	});
	return cached;
}

test('every setting the mode writes is registered by a module, with a value of its own type', () => {
	const out = survey().emitted[0];
	assert.deepEqual(list(out.missing), [], 'a lever names a setting no module registers: fix FX.LEVERS');
	assert.deepEqual(list(out.wrongType), [], 'a lever value is not of its setting\'s type');
	assert.deepEqual(list(out.repeated), []);
});

test('with every module loaded, every lever is in force', () => {
	const out = survey().emitted[0];
	assert.equal(out.values, out.levers);
});

test('Quick settings lists the switch first, the hand-picked quests box under it, then the arrow\'s Recalibrate', () => {
	assert.equal(survey().emitted[0].row, 'behavior.fastestXp');
	assert.equal(survey().emitted[0].picked, 'behavior.handPicked');
	assert.equal(survey().emitted[0].button, 'recalibrate');
});

test('a Hardcore character keeps its own Route advice, nearby objectives and deathskips: Autopilot writes none of them', () => {
	const out = runAddon({
		stubs: ['stub_world.lua', 'stub_ui.lua'],
		saved: { Polestar: 'PolestarDB = { settings = {} }' },
		addons: [{ name: 'Polestar', files: ALL }],
		script: `uistub.install()
			stub.login()
			local FX = Polestar.FastestXP
			local plain = FX.Values()
			C_GameRules = { IsHardcoreActive = function() return true end }
			local hc = FX.Values()
			emit({ plain = plain["behavior.routeAdvice"], hc = hc["behavior.routeAdvice"] == nil,
				aim = hc["behavior.whileHereAim"] == nil, skips = hc["behavior.deathskips"] == nil, reorder = hc["behavior.stepReorder"] })`,
	}).emitted[0];
	assert.equal(out.plain, false, 'a plain character: Route advice stays off under Autopilot');
	assert.equal(out.hc, true, 'Hardcore: Route advice is not written');
	assert.equal(out.aim, true);
	assert.equal(out.skips, true);
	assert.equal(out.reorder, true, 'the other levers still apply');
});

test('Autopilot on from an older table is brought up to date once, and a hand change holds', () => {
	const out = runAddon({
		stubs: ['stub_world.lua', 'stub_ui.lua'],
		saved: { Polestar: 'PolestarDB = { settings = {} }' },
		addons: [{ name: 'Polestar', files: ALL }],
		script: `uistub.install()
			stub.login()
			local FX = Polestar.FastestXP
			Polestar.Set("behavior.fastestXp", true)
			-- what an older build wrote: the order by XP and Route advice on, no table version; the reorder changed by hand
			Polestar.Set("behavior.stepReorderXp", true)
			Polestar.Set("behavior.routeAdvice", true)
			Polestar.Set("behavior.stepReorder", false)
			Polestar.Set("fastest.levers", nil)
			local before = FX.State()
			local done = FX.Upgrade()
			local changed = {}
			for _, lv in ipairs(FX.Changed()) do changed[#changed + 1] = lv.key end
			local out = { before = before, done = #done, xp = Polestar.Get("behavior.stepReorderXp"),
				advice = Polestar.Get("behavior.routeAdvice"), reorder = Polestar.Get("behavior.stepReorder"), changed = changed }
			Polestar.Set("behavior.routeAdvice", true) -- a hand change after the upgrade
			out.again = #FX.Upgrade()
			out.adviceAfter = Polestar.Get("behavior.routeAdvice")
			emit(out)`,
	}).emitted[0];
	assert.equal(out.before, 'customized');
	assert.equal(out.done, 2);
	assert.equal(out.xp, false);
	assert.equal(out.advice, false);
	assert.equal(out.reorder, false, 'a change by hand holds');
	assert.deepEqual(list(out.changed), ['behavior.stepReorder'], 'only the hand change reads as customized');
	assert.equal(out.again, 0);
	assert.equal(out.adviceAfter, true, 'a hand change after the upgrade holds');
});
