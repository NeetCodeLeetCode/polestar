'use strict';
// The quest item cleanup list (fork.questItemCleanup): the bags' leftover quest items come from the one rule the red
// border reads (QuestDB.IsObsoleteQuestItem); a row's Delete takes two presses and deletes only a slot that still
// holds the same leftover; nothing deletes without them, and a quest-starting item is never listed.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

const FILES = {
	name: 'HopHopQuest',
	files: ['Core/Init.lua', 'Core/Compat.lua', 'Core/LuaChunks.lua', 'Core/BagSlots.lua', 'Theme/Theme.xml', 'QoL/QoL.xml', 'Core/ForkFlags.lua', 'Quests/QuestDB.lua', 'Quests/BagMarks.lua', 'Quests/QuestLeftovers.lua'],
};

const SETUP = `
	local Q, q = HopHopQuest.QuestDB, stub.qol
	state = { done = {}, log = {} }
	C_QuestLog = {
		IsOnQuest = function(id) return state.log[id] == true end,
		IsQuestFlaggedCompleted = function(id) return state.done[id] == true end,
		IsRepeatableQuest = function() return false end,
	}
	Q.IsRunning = function() return true end
	Q.ObjectivesForItem = function() return nil end
	Q.IsItemNeededAhead = function() return false end
	-- 750 and 772 are quest items of quest 33 and 34, 800 a quest item of 35 that begins it.
	local tied = { [750] = { 33 }, [772] = { 34 }, [800] = { 35 } }
	Q.ItemQuests = function(id) return tied[id] end
	q.items[750] = { name = "Murloc Eye", classID = 12, icon = 111 }
	q.items[772] = { name = "Bent Spear", classID = 12, icon = 222 }
	q.items[800] = { name = "Old Letter", classID = 12, icon = 333, questID = 35 }
	q.items[900] = { name = "Linen Cloth", classID = 7, icon = 444 }
	q.addItem(0, 1, 750, 3)
	q.addItem(0, 2, 772, 1)
	q.addItem(0, 3, 800, 1)
	q.addItem(0, 4, 900, 5)
	local function names()
		local out = {}
		for i, e in ipairs(Q.LeftoverSlots()) do out[i] = e.name .. ":" .. e.count end
		return out
	end
`;

function run(script) {
	return runAddon({ stubs: ['stub_qol.lua'], addons: [FILES], login: true, script: `${SETUP}\n${script}` }).emitted;
}

test('the list holds the bags\' leftover quest items by the red border\'s rule, and never an item that begins a quest', () => {
	// Quests 33 and 34 in the log: their items are needed (a quest item no quest took is a leftover since #4272).
	const out = run(`
		state.log[33], state.log[34] = true, true
		emit(names())
		state.log[33], state.done[33] = nil, true
		emit(names())
		state.log[34], state.done[34] = nil, true
		state.done[35] = true
		emit(names())
		state.log[33] = true
		emit(names())`);
	assert.equal(Object.keys(out[0]).length, 0, 'both quests in the log: nothing is a leftover');
	assert.deepEqual(out[1], ['Murloc Eye:3']);
	assert.deepEqual(out[2], ['Bent Spear:1', 'Murloc Eye:3'], 'the item that begins a quest (Old Letter) is never listed');
	assert.deepEqual(out[3], ['Bent Spear:1'], 'a quest in the log asks for the item again: it leaves the list');
});

test('Delete takes two presses on the same slot; a changed slot or a late second press deletes nothing', () => {
	const out = run(`
		state.done[33], state.done[34] = true, true
		local list = Q.LeftoverSlots()
		local eye = list[2]
		local r1 = Q.PressLeftover(eye)
		emit({ r1, #(q.deleted or {}), Q.ArmedLeftover() ~= nil })
		-- A second press after the arming runs out arms again.
		stub.time = (stub.time or 0) + 10
		GetTime = function() return stub.time end
		local r2 = Q.PressLeftover(eye)
		emit({ r2, #(q.deleted or {}) })
		local r3 = Q.PressLeftover(eye)
		emit({ r3, q.deleted and q.deleted[1] or false, #Q.LeftoverSlots() })
		-- The stack changed since the list was drawn: a press on the old row changes nothing.
		local spear = Q.LeftoverSlots()[1]
		Q.PressLeftover(spear)
		q.bags[0].slots[2].stackCount = 2
		emit({ Q.PressLeftover(spear), #(q.deleted or {}) })
		-- A quest in the log asks for the item now.
		state.log[34] = true
		emit({ Q.PressLeftover(Q.LeftoverSlots()[1] or spear), #(q.deleted or {}) })`);
	assert.deepEqual(out[0], ['armed', 0, true], 'the first press arms and deletes nothing');
	assert.deepEqual(out[1], ['armed', 0], 'after the arming ran out the next press only arms again');
	assert.deepEqual(out[2], ['deleted', 750, 1], 'the second press within the time deletes the item');
	assert.deepEqual(out[3], ['changed', 1], 'a changed stack is not deleted');
	assert.deepEqual(out[4], ['changed', 1], 'an item a quest in the log asks for is not deleted');
});

test('with the switch off a press deletes nothing', () => {
	const out = run(`
		state.done[33] = true
		HopHopQuest.Set("fork.questItemCleanup", false)
		local e = Q.LeftoverSlots()[1]
		emit({ Q.PressLeftover(e), Q.PressLeftover(e), #(q.deleted or {}) })`);
	assert.deepEqual(out[0], ['changed', 'changed', 0]);
});

test('the bag-space button offers grey junk first, then a leftover no quest in the log asks for, never a quest starter', () => {
	const out = runAddon({
		before: SETUP,
		addons: [{ name: 'HopHopQuest', files: ['Core/Init.lua', 'Core/Compat.lua', 'Core/LuaChunks.lua', 'Core/BagSlots.lua', 'Quests/QuestDB.lua', 'Quests/BagMarks.lua', 'QoL/QoL.lua', 'QoL/Space.lua'] }],
		script: STUBS + `
		s.done[10] = true
		s.level[20], s.avail[20] = 12, "grey"
		-- Bag 0: slot 1 item 2 (grey quest), slot 2 item 1 (handed in), slot 3 a grey-quality junk item worth 5.
		local bag = { { itemID = 2, stackCount = 1, hasNoValue = true }, { itemID = 1, stackCount = 1, hasNoValue = true }, { itemID = 77, stackCount = 1, quality = 0 } }
		local starter = {}
		local C = HopHopQuest.QoL.Client
		C.QUALITY_POOR, C.QUALITY_COMMON = 0, 1
		C.NumBags = function() return 0 end
		C.NumSlots = function() return #bag end
		C.SlotInfo = function(_, slot) return bag[slot] end
		C.SellPrice = function() return 5 end
		C.SlotSellPrice = function() return 5 end
		C.SlotQuest = function(_, slot) return bag[slot].itemID ~= 77 end
		C.SlotStartsQuest = function(_, slot) return starter[slot] end
		HopHopQuest.QoL.Marks = { Protected = function() return false end, Junk = function() return false end }
		local Space = HopHopQuest.QoL.Space
		-- A leftover has no sell price, so it would always be the cheapest: the grey item goes first.
		local j = Space.Cheapest()
		emit({ j.slot, j.id })
		-- The grey item gone: the leftover is offered.
		bag[3] = {}
		j = Space.Cheapest()
		emit({ j.slot, j.id })
		-- Abandoning-only: a grey quest still in the log keeps its item out of the delete.
		s.log[20], s.objectives[2] = true, {}
		bag[2] = { itemID = 1, stackCount = 1, hasNoValue = true }
		starter[2] = 99
		j = Space.Cheapest()
		emit(j and { j.slot, j.id } or false)
		-- An item handed over by a quest in the log (Q.LogHandsOver) is never a leftover or offered for deletion (#5902).
		starter[2] = nil
		Q.LogHandsOver = function(id) return id == 1 end
		emit({ leftover = Q.LeftoverQuests(1) ~= nil, deletable = Q.IsDeletableLeftover(1), space = Space.Cheapest() ~= nil })
	` }).emitted;
	assert.deepEqual(out, [[3, 77], [1, 2], false, { leftover: false, deletable: false, space: false }]);
});
