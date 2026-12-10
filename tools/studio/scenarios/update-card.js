'use strict';
// The update card and the guide window's update line (UI/UpdateCard.lua,
// Core/Update.lua; #1656), and the report window's warning: a Tauren Hunter
// on the shipped Barrens guide runs HopHopQuest build 23. One build behind, a
// player on build 24 says so; two behind, a player on build 25. Each at the
// window's default and narrowest widths. Needs a checkout with
// UI/UpdateCard.lua (--checkout <update-card worktree>).

const NARROW = `HopHopQuest.Set("ui.width", HopHopQuest.UI.MIN_WIDTH)
stub.advance(0.5)`;

// One behind: a player runs build 24.
const ONE = `HopHopQuest.version = "0.3.6"
stub.addonMeta.HopHopQuest = { ["X-Build-Number"] = "23" }
HopHopQuest.Update.NotePeer(24)`;
// Two behind: a player runs build 25.
const TWO = `HopHopQuest.version = "0.3.6"
stub.addonMeta.HopHopQuest = { ["X-Build-Number"] = "23" }
HopHopQuest.Update.NotePeer(25)`;
const SHOW = `HopHopQuest.UI.UpdateCard.Show(true)
stub.advance(0.5)
HopHopQuest.UI.GuideFrame.Layout()
stub.advance(0.5)`;

module.exports = {
	title: 'The update card, the guide window\'s update line and the report window\'s warning (#1656)',
	character: { race: 'Tauren', cls: 'HUNTER', faction: 'Horde', level: 17, money: 4200 },
	place: { map: 1413, x: 51.6, y: 30.1, zone: 'The Barrens', subzone: 'The Crossroads' },
	guide: { id: 'forever/horde/02-the-barrens', play: 55, hours: 1.5 },
	settings: { 'behavior.offerClassQuests': false },
	window: [1440, 690],
	capture: ['HopHopQuestGuideFrame', 'HopHopQuestClassToast'],
	shots: {
		'one-behind': {
			title: 'One build behind: the card, and "HopHopQuest build 24 is out: you\'re on build 23." with Update',
			lua: `${ONE}\n${SHOW}`,
		},
		'one-behind-narrow': {
			title: 'The same at the window\'s narrowest width',
			lua: `${ONE}\n${NARROW}\n${SHOW}`,
		},
		'two-behind': {
			title: 'Two builds behind (a player on build 25): the stronger line, no close button',
			lua: `${TWO}\n${SHOW}`,
		},
		'two-behind-narrow': {
			title: 'The same at the window\'s narrowest width',
			lua: `${TWO}\n${NARROW}\n${SHOW}`,
		},
		report: {
			title: 'The report window, one behind: the warning line at its top',
			capture: ['HopHopQuestReport'],
			lua: `${ONE}\n${SHOW}\nHopHopQuest.UI.ShowReport()\nstub.advance(0.5)`,
		},
	},
};
