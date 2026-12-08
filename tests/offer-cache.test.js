'use strict';
// The offer rule's answer is kept per quest and asker (Engine Own.offerCheck) and the report lists only what the Codex
// still shuts (Engine.OfferDisagreements): a quest opened since (its prerequisite handed in, a level gained) leaves the list.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

const script = `
w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.moveTo(1429, 42.5, 36.0)
w.setLevel(10)
stub.login()
local E = HopHopQuest.Engine
local done, rec = false, { id = 70, title = "Rig Wars", level = 12, minLevel = 20, pre = { 71 } }
HopHopQuest.Codex.Quest = function(id) if id == 70 then return rec end end
HopHopQuest.Compat.IsQuestCompleted = function(id) return id == 71 and done end
local out = {}
local function list() local n = {} for _, d in ipairs(E.OfferDisagreements()) do n[#n + 1] = d.quest .. ":" .. d.who end return table.concat(n, ",") end
out.first = E.OfferCheck(70, "guide") or false
out.dup = list()
E.OfferCheck(70, "later guide")
out.both = list()
w.setLevel(25); stub.fire("PLAYER_LEVEL_UP", 25); stub.advance(0.6)
out.afterLevel = E.OfferCheck(70, "guide") or false
done = true; stub.fire("QUEST_LOG_UPDATE")
out.afterPre = list()
emit(out)`;

const out = runAddon({ stubs: ['stub_world.lua'], addons: ['HopHopQuest'], script }).emitted[0];

test('a shut quest is listed once, the guide first', () => {
	assert.ok(out.first, JSON.stringify(out));
	assert.equal(out.dup, '70:guide');
	assert.equal(out.both, '70:guide', 'one line for the quest, not one per asker');
});

test('a level gained is read again, with no quest event', () => {
	assert.equal(out.afterLevel, 'pre', JSON.stringify(out));
});

test('a quest the Codex opens since is not listed, without asking again', () => {
	assert.equal(out.afterPre, '', JSON.stringify(out));
});
