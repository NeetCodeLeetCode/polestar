'use strict';
// The quest tooltip a quest row shows on hover (addon/HopHopQuest/UI/UI.lua,
// UI.QuestTip): the quest's name over its level, zone and faction (the
// client and the quest database), its objectives while it is in the log and
// the row's own lines. Hovering a row of the quest room's lists
// (UI/QuestRoom.lua) shows it; leaving the row hides it. Against the real
// Core, Theme and UI and the fakes of tests/lua/stub_ui.lua.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

const FILES = ['Core/Core.xml', 'Theme/Theme.xml', 'UI/UI.xml'];

function run(script) {
	return runAddon({
		stubs: ['stub_world.lua', 'stub_ui.lua'],
		addons: [{ name: 'HopHopQuest', files: FILES }],
		script: `uistub.install()
stub.login()
local C = HopHopQuest.Compat
C.GetQuestLevel = function(q) return q == 1 and 18 or nil end
C.GetAreaName = function(id) return id == 11 and "Wetlands" or nil end
C.GetQuestObjectives = function(q) if q == 1 then return { { text = "Crawler Mucus: 3/8", finished = false } } end end
HopHopQuest.QuestDB = HopHopQuest.QuestDB or {}
local Q = HopHopQuest.QuestDB
Q.IsLoaded = function() return true end
Q.GetQuest = function(id) if id == 1 then return { id = 1, title = "Crawler Mucus", level = 18, minLevel = 15, zone = 11, faction = "Alliance" } end end
${script}`,
	}).emitted[0];
}

test('UI.QuestTip: name, level from its minimum, zone, faction, objectives, then the extra lines', () => {
	const out = run(`local owner = CreateFrame("Frame", nil, UIParent)
HopHopQuest.UI.QuestTip(owner, 1, "ANCHOR_RIGHT", { "A line of the row" })
emit({ lines = GameTooltip.lines, owner = GameTooltip:GetOwner() == owner, anchor = GameTooltip.anchor })`);
	assert.deepEqual(out.lines, [
		'Crawler Mucus',
		'Level | 18 (from 15)',
		'Zone | Wetlands',
		'Faction | Alliance',
		'Crawler Mucus: 3/8',
		'A line of the row',
	]);
	assert.ok(out.owner);
	assert.equal(out.anchor, 'ANCHOR_RIGHT');
});

test('UI.QuestTip: a quest nothing knows shows its id alone', () => {
	const out = run(`HopHopQuest.QuestDB.IsLoaded = function() return false end
local owner = CreateFrame("Frame", nil, UIParent)
HopHopQuest.UI.QuestTip(owner, 999)
emit({ lines = GameTooltip.lines })`);
	assert.deepEqual(out.lines, ['Quest 999']);
});

test('a "Not part of your route" row shows the quest tooltip on hover and hides it on leave', () => {
	const out = run(`HopHopQuest.RoutePlan = HopHopQuest.RoutePlan or {}
HopHopQuest.RoutePlan.OffRoute = function() return { { quest = 1, title = "Crawler Mucus" } } end
HopHopQuest.UI.ShowQuestRoom("offroute", "x")
local r = HopHopQuestQuestRoom.rows[1]
r:GetScript("OnEnter")(r)
local lines, owned = GameTooltip.lines, GameTooltip:GetOwner() == r and GameTooltip:IsShown()
r:GetScript("OnLeave")(r)
emit({ lines = lines, owned = owned, hidden = not GameTooltip:IsShown(), abandon = r.Abandon:IsShown(),
	abandonOwnHover = r.Abandon:GetScript("OnEnter") ~= r:GetScript("OnEnter") })`);
	assert.ok(out.owned, 'the row owns the shown tooltip');
	assert.deepEqual(out.lines, [
		'Crawler Mucus',
		'Level | 18 (from 15)',
		'Zone | Wetlands',
		'Faction | Alliance',
		'Crawler Mucus: 3/8',
		'Not in any guide of your route',
		'Its work and hand-in show on the way when you are near them.',
	]);
	assert.ok(out.hidden, 'leaving the row hides it');
	assert.ok(out.abandon, 'the Abandon button stays');
	assert.ok(out.abandonOwnHover, 'the Abandon button keeps its own hover');
});

test('every quest room list shows the quest tooltip on its rows: the finished quests carried', () => {
	const out = run(`HopHopQuest.RoutePlan = HopHopQuest.RoutePlan or {}
HopHopQuest.RoutePlan.Carried = function() return { { quest = 1, title = "Crawler Mucus", xp = 800 } } end
HopHopQuest.RoutePlan.Ender = function() return { name = "Mountaineer Rockgar", zone = "Wetlands", npc = 1 } end
HopHopQuest.UI.ShowQuestRoom("carried")
local r = HopHopQuestQuestRoom.rows[1]
r:GetScript("OnEnter")(r)
emit({ lines = GameTooltip.lines, owned = GameTooltip:GetOwner() == r })`);
	assert.ok(out.owned);
	assert.equal(out.lines[0], 'Crawler Mucus');
	assert.ok(out.lines.includes('Zone | Wetlands'), out.lines.join(' / '));
	assert.equal(out.lines.at(-1), 'Mountaineer Rockgar, Wetlands  ·  800 XP');
});

// What a quest is worth (RoutePlan.Worth), from what the route's sums read: the
// Codex's XP against the level's, a loot's drop chance, grey for the level
// (#2637).
function worth(codex, script) {
	return run(`local C = HopHopQuest.Compat
C.GetPlayerInfo = function() return { level = 20 } end
C.IsQuestReadyForTurnIn = function() return false end
C.IsQuestTrivial = function(qlvl, level) return qlvl <= level - 8 end
local codex = ${codex}
HopHopQuest.Codex = HopHopQuest.Codex or {}
HopHopQuest.Codex.Quest = function(id) return codex.quests[id] end
HopHopQuest.Codex.Item = function(id) return codex.items and codex.items[id] end
HopHopQuest.Codex.Npc = function(id) return codex.npcs and codex.npcs[id] end
HopHopQuest.RoutePlan.Carried = function() return {} end
HopHopQuest.RoutePlan.Unneeded = function() return { { quest = 1, title = "Crawler Mucus", status = "unplanned" } } end
${script}`);
}

const HOVER = `local r = HopHopQuestQuestRoom.rows[1]
r:GetScript("OnEnter")(r)
emit({ why = r.Why:GetText(), xp = r.XP:IsShown() and r.XP:GetText() or false, lines = GameTooltip.lines })`;

test('a Make room row says its XP is low for the walk; the tooltip keeps why the route leaves it and the XP', () => {
	const out = worth('{ quests = { [1] = { level = 18, xp = 500, objectives = {} } } }', `HopHopQuest.UI.ShowQuestRoom()\n${HOVER}`);
	assert.equal(out.why, 'Low XP for the walk');
	assert.equal(out.xp, '500 XP', 'its XP in the right column');
	assert.deepEqual(out.lines.slice(-3), ['Not handed in on this route', 'Low XP for the walk', '500 XP']);
});

test('XP between low and good is measured but has no words: the row keeps the route\'s reason and the tooltip the XP', () => {
	const out = worth('{ quests = { [1] = { level = 18, xp = 1200, objectives = {} } } }', `local k, t, xp = HopHopQuest.RoutePlan.Worth(1)
HopHopQuest.UI.ShowQuestRoom()\n${HOVER.replace('emit({', 'emit({ key = k, xp = xp, ')}`);
	assert.equal(out.key, 'mid');
	assert.equal(out.why, 'Not handed in on this route');
	assert.equal(out.lines.at(-2), '1,200 XP');
	assert.equal(out.lines.at(-1), 'Its work and hand-in show on the way when you are near them.');
});

test('a Make room row says a good-XP quest is worth keeping', () => {
	const out = worth('{ quests = { [1] = { level = 18, xp = 3000, objectives = {} } } }', `HopHopQuest.UI.ShowQuestRoom()\n${HOVER}`);
	assert.equal(out.why, 'Good XP: worth keeping');
	assert.equal(out.xp, '3,000 XP');
});

test('a row between low and good XP keeps the route\'s reason and still shows its XP', () => {
	const out = worth('{ quests = { [1] = { level = 18, xp = 1500, objectives = {} } } }', `HopHopQuest.UI.ShowQuestRoom()\n${HOVER}`);
	assert.equal(out.why, 'Not handed in on this route');
	assert.equal(out.xp, '1,500 XP', 'its XP in the right column without a verdict');
	// The fork's last tooltip line says On the way offers the quest's work; the XP is the line before it.
	assert.equal(out.lines.at(-2), '1,500 XP');
	const off = worth('{ quests = { [1] = { level = 18, xp = 1500, objectives = {} } } }', `HopHopQuest.RoutePlan.OffRoute = function() return { { quest = 1, title = "Crawler Mucus" } } end
HopHopQuest.UI.ShowQuestRoom("offroute", "x")\n${HOVER}`);
	assert.equal(off.why, 'Not in any guide of your route');
	assert.equal(off.xp, '1,500 XP');
});

test('a grey "Not part of your route" row shows the XP it still gives', () => {
	const out = worth('{ quests = { [1] = { level = 10, xp = 800, objectives = {} } } }', `C.GetQuestLevel = function() return 10 end
HopHopQuest.RoutePlan.OffRoute = function() return { { quest = 1, title = "Crawler Mucus" } } end
HopHopQuest.UI.ShowQuestRoom("offroute", "x")\n${HOVER}`);
	assert.equal(out.why, 'Grey for your level');
	assert.match(String(out.xp), /^\d[\d,]* XP$/);
});

test('a loot it still needs that drops rarely reads "Rare drop, slow", even with good XP', () => {
	const codex = `{ quests = { [1] = { level = 18, xp = 3000, objectives = { { type = "item", id = 5, count = 8 } } } },
	items = { [5] = { sources = { { type = "drop", npc = 7, chance = 3 } } } }, npcs = { [7] = { level = 18 } } }`;
	const out = worth(codex, `HopHopQuest.UI.ShowQuestRoom()\n${HOVER}`);
	assert.equal(out.why, 'Rare drop, slow');
	assert.equal(out.xp, '3,000 XP');
	const common = worth(codex.replace('chance = 3', 'chance = 60'), `HopHopQuest.UI.ShowQuestRoom()\n${HOVER}`);
	assert.equal(common.why, 'Good XP: worth keeping');
});

test('a "Not part of your route" row says a grey quest is grey for your level; nothing known keeps the route\'s reason', () => {
	const out = worth('{ quests = {} }', `C.GetQuestLevel = function() return 10 end
HopHopQuest.RoutePlan.OffRoute = function() return { { quest = 1, title = "Crawler Mucus" } } end
HopHopQuest.UI.ShowQuestRoom("offroute", "x")\n${HOVER}`);
	assert.equal(out.why, 'Grey for your level');
	assert.deepEqual(out.lines.slice(-2), ['Not in any guide of your route', 'Grey for your level']);
	const none = worth('{ quests = {} }', `HopHopQuest.RoutePlan.OffRoute = function() return { { quest = 1, title = "Crawler Mucus" } } end
HopHopQuest.UI.ShowQuestRoom("offroute", "x")\n${HOVER}`);
	assert.equal(none.why, 'Not in any guide of your route');
	assert.equal(none.lines.at(-2), 'Not in any guide of your route');
});
