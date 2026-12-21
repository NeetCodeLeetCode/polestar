'use strict';
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

test('Gear advice distinguishes a loaded API from one that can compare equipment', () => {
	const [notes] = runAddon({
		stubs: ['stub_world.lua', 'stub_ui.lua'],
		addons: ['HopHopQuest'],
		login: true,
		script: `
			HopHopQuest.UI.LoadOptions()
			local O = HopHopQuest.UI.Options
			local function note(api)
				ForeverLevelingBiS_API = api
				HopHopQuest.Gear.Invalidate("flbis")
				O.Select("guide")
				HopHopQuest.UI.ShowOptions("questing")
				O.Select("questing", "Rewards & gear")
				for _, card in ipairs(O.view.cards) do
					if card:IsShown() and card.psName == "Gear advice" then
						local n = rawget(card, "SectionNote")
						return n and n:IsShown() and n:GetText()
					end
				end
			end
			local full = { version = 2, GetGain = function() return 1 end }
			local absent = note(nil)
			local arrows = note({ version = 1, IsUpgrade = function() return true end })
			local incomplete = note({ version = 2 })
			local connected = note(full)
			HopHopQuest.Set("gear.useFlbis", false)
			emit({ absent = absent, arrows = arrows, incomplete = incomplete, connected = connected, disabled = note(full) })
		`,
	}).emitted;
	assert.match(notes.absent, /install ForeverLevelingBiS/);
	assert.match(notes.arrows, /gear comparisons are unavailable/);
	assert.equal(notes.incomplete, notes.arrows);
	assert.match(notes.connected, /connected automatically/);
	assert.match(notes.disabled, /Turn on Use Forever Leveling BiS/);
});
