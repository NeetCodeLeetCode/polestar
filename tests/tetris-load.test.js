'use strict';
// Tetris by beemerwt, one of the flight games in HopHopQuest_Arcade (games/tetris; Maps/Arcade.lua opens it): loaded
// with the folder on the first /hophopquest tetris, as the client does, its window in HopHopQuest's language, and put away
// with its run saved by a fight.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

const login = { addons: ['HopHopQuest'], stubs: ['stub_world.lua'], login: true };
// HopHopQuest_Arcade in the AddOns list, loadable on demand, as the client gives it.
const ARCADE = 'stub.addons[#stub.addons + 1] = { name = "HopHopQuest_Arcade", reason = "DEMAND_LOADED" }';

test('Tetris loads with HopHopQuest_Arcade on the first /hophopquest tetris and opens its window', () => {
	const { emitted } = runAddon({
		...login,
		script: `${ARCADE}
local before = HopHopQuestTetrisAPI == nil and not C_AddOns.IsAddOnLoaded("HopHopQuest_Arcade")
HopHopQuest.RunCommand("tetris")
emit({ before = before, loaded = C_AddOns.IsAddOnLoaded("HopHopQuest_Arcade"), active = HopHopQuest.Arcade.Active(),
  shown = HopHopQuestTetrisAPI.IsOpen(), run = HopHopQuestTetris.Run() ~= nil })`,
	});
	assert.deepEqual(emitted, [{ before: true, loaded: true, active: 'tetris', shown: true, run: true }]);
});

test('Tetris window uses translated labels and falls back to English', () => {
	const { emitted } = runAddon({
		...login,
		script: `${ARCADE}
HopHopQuest.L.Next = "Suivant"
HopHopQuest.RunCommand("tetris")
local labels = {}
for _, region in ipairs(HopHopQuestTetrisFrame.regions) do
  if region.kind == "FontString" then labels[region:GetText()] = true end
end
emit({ translated = labels.Suivant == true, fallback = labels.Hold == true,
  englishNext = labels.Next == true })`,
	});
	assert.deepEqual(emitted, [{ translated: true, fallback: true, englishNext: false }]);
});

test('a fight on the ground saves, pauses and closes Tetris, and it opens again after', () => {
	const { emitted } = runAddon({
		...login,
		script: `${ARCADE}
HopHopQuest.RunCommand("tetris")
local open = HopHopQuestTetrisAPI.IsOpen()
stub.inCombat = true
stub.fire("PLAYER_REGEN_DISABLED")
local fight = { open = HopHopQuestTetrisAPI.IsOpen(), paused = HopHopQuestTetris.Run().paused }
local said = 0
for _, line in ipairs(stub.messages) do
  if line:find("Tetris is saved and paused for the fight: type /hophopquest tetris to continue.", 1, true) then said = said + 1 end
end
stub.inCombat = false
stub.fire("PLAYER_REGEN_ENABLED")
HopHopQuest.RunCommand("tetris")
emit({ open = open, fight = fight, said = said, again = HopHopQuestTetrisAPI.IsOpen() })`,
	});
	assert.deepEqual(emitted, [{ open: true, fight: { open: false, paused: true }, said: 1, again: true }]);
});

test('Tetris window sets its score and key lists flush left, not centred ragged against the board', () => {
	const { emitted } = runAddon({
		...login,
		script: `${ARCADE}
HopHopQuest.RunCommand("tetris")
local wrong = {}
for _, region in ipairs(HopHopQuestTetrisFrame.regions) do
  if region.kind == "FontString" and (region.justifyH or "CENTER") ~= "LEFT" then wrong[#wrong + 1] = region:GetText() end
end
emit({ count = #wrong, wrong = table.concat(wrong, " / ") })`,
	});
	assert.deepEqual(emitted, [{ count: 0, wrong: '' }]);
});
