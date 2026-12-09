'use strict';
// Guide kinds (Core/Guides.lua, GuideKinds; docs/GUIDE_FORMAT.md, "Guide kind"): a guide's `kind`, else its
// category's, decides the guide window's parts and its menu. A profession guide's XP row is its skill line
// (no XP an hour, no pace), and its menu leads with its trainer and has no Free mode, quest hand-ins or quest
// log clean-up; a leveling guide keeps all of them; a part's setting still turns it off.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

const script = (guide, setup = '') => `
w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.moveTo(1429, 48, 42)
HopHopQuest.RegisterPack({ addon = "HopHopQuest_Test", id = "test", format = 1, title = "Test", author = "Test", version = "1", license = "MIT" })
HopHopQuest.Set("behavior.suggestFrom", "test")
HopHopQuest.RegisterGuide(${guide})
stub.login()
stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)
HopHopQuest.Set("ui.shown", true)
local C = HopHopQuest.Compat
C.GetSkillRank = function(line) if line == 197 or line == "Tailoring" then return 87, 150 end return nil end
C.GetSkillLineName = function(line) return line == 197 and "Tailoring" or nil end
HopHopQuest.Handins.Ready = function() return { 1, 2 } end
HopHopQuest.RoutePlan.Unneeded = function() return { { quest = 1 } } end
${setup}
local E = HopHopQuest.Engine
E.SetGuide("test/kind")
local GF = HopHopQuest.UI.GuideFrame
GF.Layout(); stub.advance(1)
GF.UpdateXP({ rate = 12000, timeToLevel = 1800 })
local W = HopHopQuest.Widgets
local got
local show = W.ShowMenu
W.ShowMenu = function(_, items) got = items end
GF.OpenMenu(CreateFrame("Button", nil, UIParent))
-- The fork's menu folds (UI/GuideMenuGroups.lua) put the quest log rows on the More page: open it to list them.
local level1 = got or {}
for _, it in ipairs(level1) do
	if it.text == "More" and it.onClick then it.onClick() break end
end
if got ~= level1 then
	local both = {}
	for _, it in ipairs(level1) do both[#both + 1] = it end
	for i = 3, #got do both[#both + 1] = got[i] end
	got = both
end
W.ShowMenu = show
local menu = {}
for _, it in ipairs(got or {}) do
	if it.separator then menu[#menu + 1] = "-" elseif it.bar then menu[#menu + 1] = "bar" else menu[#menu + 1] = it.text end
end
local shown = {}
for _, l in ipairs(GF.lines) do
	if l:IsShown() then shown[#shown + 1] = l.Text:GetText() or "" end
end
emit({ kind = E.GuideKind(), xp = GF.xp.psHas and GF.xp.Text:GetText() or false, menu = menu, shown = shown })`;

// An empty Lua table is emitted as {}, not []: the lines of the window shown, as a list.
const shownLines = (out) => Object.values(out.shown);

const PROFESSION = (extra = '') => `{ id = "test/kind", pack = "test", title = "Tailoring 1-300", minLevel = 5, maxLevel = 60, category = "Professions"${extra},
	sections = { { skill = "Tailoring", skillLine = 197, from = 1, to = 150 } },
	steps = {
		{ title = "Woolen Cape to 100", goals = { { t = "craft", spell = 2402, spellName = "Woolen Cape", item = 2580, itemName = "Woolen Cape", skillLine = 197, untilSkill = 100, yellow = 80, grey = 115 } } },
		{ title = "Artisan Tailoring", goals = { { t = "level", level = 35 }, { t = "train", skill = "Tailoring", skillLine = 197, rank = 200, rankMax = 300 } } },
	} }`;

const LEVELING = `{ id = "test/kind", pack = "test", title = "Elwynn", minLevel = 1, maxLevel = 20,
	steps = { { goals = { { t = "accept", quest = 7, title = "Kobold Camp Cleanup", npc = 197, npcName = "Marshal McBride" } } } } }`;

const run = (guide, setup) => runAddon({ stubs: ['stub_world.lua'], addons: ['HopHopQuest'], script: script(guide, setup) }).emitted[0];

test('a profession guide: no XP or pace (its skill is the meter over the step); its menu leads with its trainer, no hand-ins, Free mode or log clean-up', () => {
	const out = run(PROFESSION());
	assert.equal(out.kind, 'profession', 'the Professions category');
	assert.equal(out.xp, false, 'the skill meter (UI/GuideFrameKindCraft.lua) says the skill; the XP row has nothing left');
	assert.ok(!out.menu.some((t) => /Hand in finished|None to hand in|Clean up quest log|Quest log is clean|Free mode/.test(t)), out.menu.join(' | '));
	assert.deepEqual(out.menu.slice(0, 4), ['bar', '-', 'Nearest Tailoring trainer', '-'], 'the trainer first, after the window toggles');
});

test('a leveling guide is unchanged: XP and pace, hand-ins and the log clean-up in the menu, no skill line', () => {
	const out = run(LEVELING);
	assert.ok(out.xp && out.xp.includes('XP/h') && !out.xp.includes('Tailoring'), String(out.xp));
	assert.ok(out.menu.includes('Hand in finished quests (2)') && out.menu.includes('Clean up quest log (1)'), out.menu.join(' | '));
	assert.ok(!out.menu.some((t) => /trainer/.test(t)), out.menu.join(' | '));
});

test('no kind has a hand-in row: two finished quests in the log put no line in the window, and the menu still counts them where the kind has the entry', () => {
	for (const [name, guide] of [['leveling', LEVELING], ['profession', PROFESSION()]]) {
		const out = run(guide);
		assert.deepEqual(shownLines(out).filter((t) => /ready to hand in/i.test(t)), [], `${name}: ${shownLines(out).join(' | ')}`);
	}
	assert.ok(run(LEVELING).menu.includes('Hand in finished quests (2)'), 'the menu counts them');
	const parts = runAddon({ stubs: ['stub_world.lua'], addons: ['HopHopQuest'], script: `stub.login()
local n = 0
for _, def in pairs(HopHopQuest.GuideKinds.KINDS) do
	if def.parts and def.parts.handinRow ~= nil then n = n + 1 end
end
emit({ n = n })` }).emitted[0];
	assert.equal(parts.n, 0, 'no kind names a hand-in row part');
});

test('`kind` beats the category; a part turned off in the settings stays off in a leveling guide', () => {
	assert.equal(run(PROFESSION(', kind = "reputation"')).kind, 'reputation');
	assert.equal(run(PROFESSION(', kind = "nonsense"')).kind, 'profession', 'a kind HopHopQuest does not know: the category');
	assert.equal(run(LEVELING, 'HopHopQuest.Set("guideWindow.xpLine", false)').xp, false);
});

const DUNGEON = (extra = '') => `{ id = "test/kind", pack = "test", title = "Blackfathom Deeps", minLevel = 20, maxLevel = 30, category = "Dungeons"${extra},
	steps = { { goals = { { t = "accept", quest = 7, title = "Kobold Camp Cleanup", npc = 197, npcName = "Marshal McBride" } } } } }`;

test('a dungeon guide has no hand-in row either, whatever the log holds; its menu still counts the finished quests', () => {
	const guides = [['the Dungeons category', DUNGEON()], ['kind dungeon', DUNGEON(', kind = "dungeon"')],
		['kind beats a leveling category', LEVELING.replace('maxLevel = 20,', 'maxLevel = 20, kind = "dungeon",')]];
	for (const [name, guide] of guides) {
		const out = run(guide);
		assert.equal(out.kind, 'dungeon', name);
		assert.deepEqual(shownLines(out).filter((t) => /ready to hand in/i.test(t)), [], `${name}: ${shownLines(out).join(' | ')}`);
		assert.ok(out.menu.includes('Hand in finished quests (2)'), `${name}: ${out.menu.join(' | ')}`);
	}
});
