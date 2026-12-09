'use strict';
// While you're here, items for your other guides (#4942; behavior.whileHereOtherTabs, Engine Own.hereTab): a level
// 18 Tauren Hunter follows the shipped Barrens guide near Camp Taurajo with a Cooking guide open in a second tab, its
// step asking for 55 Strider Meat; the plainstriders around drop it, so the leveling tab's While you're here says
// "Cooking: Strider Meat 12/55", under it the creature that drops it. In the house look, standard, Atlas and compact.
const skins = require('./skins');

// A Cooking guide as the second tab: its live step collects Strider Meat from the plainstriders by Camp Taurajo.
const COOKING_TAB = `HopHopQuest.RegisterPack({ addon = "HopHopQuest_Studio", id = "studio", format = 1, title = "Studio", author = "Studio", version = "1", license = "MIT" })
HopHopQuest.RegisterGuide({ id = "studio/cooking", pack = "studio", title = "Cooking 1-300", category = "Professions", minLevel = 1, maxLevel = 60,
	steps = {
		{ title = "Get 55 Strider Meat", goals = {
			{ t = "collect", item = 5469, itemName = "Strider Meat", count = 55, candidates = {
				{ npc = 3244, npcName = "Greater Plainstrider", map = 1413, x = 45.2, y = 58.3, lvl = { min = 12, max = 13 }, rate = 0.6, spawns = 9 } } } } },
		{ title = "Cook 55 Strider Stews", goals = { { t = "task", text = "Cook" } } },
	} })
local E = HopHopQuest.Engine
local _, active = E.GetTabs()
E.OpenTab("studio/cooking", false)
E.SelectTab(active)
stub.world.addItem(5469, 12)
stub.world.moveTo(1413, 44.50, 59.14); play.syncZone()
studio.clearHeadsUps()
stub.advance(3)
HopHopQuest.UI.GuideFrame.Layout()
stub.advance(0.5)`;

const LAYOUTS = {
	standard: '',
	atlas: `${skins.loadSkin('HopHopQuest_Skins')}\nHopHopQuest.Set("ui.layout", "atlas")\nstub.advance(0.5)`,
	compact: 'HopHopQuest.Set("ui.compact", true)\nstub.advance(0.5)',
};

const shots = {};
for (const [layout, set] of Object.entries(LAYOUTS)) {
	shots[layout] = {
		title: `The Barrens guide, a Cooking tab open: "Cooking: Strider Meat 12/55" in While you're here (${layout})`,
		capture: layout === 'atlas' ? ['HopHopQuestGuideFrame', 'HopHopQuestGuideFrameCards'] : ['HopHopQuestGuideFrame'],
		lua: `${skins.pick('hophopquest', null)}\n${set}\n${COOKING_TAB}`,
	};
}

module.exports = {
	title: 'While you\'re here: items for your other guides (other-tab-items)',
	character: { race: 'Tauren', cls: 'HUNTER', faction: 'Horde', level: 18, money: 4200 },
	place: { map: 1413, x: 44.5, y: 59.14, zone: 'The Barrens', subzone: 'Camp Taurajo' },
	guide: { id: 'forever/horde/02-the-barrens', play: 39, hours: 1 },
	settings: { 'behavior.offerClassQuests': false, 'dungeons.headsUp': false },
	window: [1440, 690],
	art: skins.art,
	data: { items: [5469] },
	capture: ['HopHopQuestGuideFrame'],
	shots,
};
