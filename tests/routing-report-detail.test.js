'use strict';
// The routing report's detail sections: the arrow's source and chain (Nav/ArrowLog.lua, UI/RoutingReportArrow.lua),
// Next stop's weighed places (Core/NextStopLog.lua, UI/RoutingReportNextStop.lua) and the pace, Autopilot and route
// advice lines (UI/RoutingReportPace.lua). Against the real Core, Theme, Nav and UI and the fakes of tests/lua/stub_ui.lua.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

const FILES = ['Core/Core.xml', 'Theme/Theme.xml', 'Nav/Nav.xml', 'UI/UI.xml'];

function run(script) {
	return runAddon({
		stubs: ['stub_world.lua', 'stub_ui.lua'],
		saved: { HopHopQuest: 'HopHopQuestDB = { settings = {} }' },
		addons: [{ name: 'HopHopQuest', files: FILES }],
		script: `uistub.install({ noNav = true })
stub.login()
local GF, UI, N = HopHopQuest.UI.GuideFrame, HopHopQuest.UI, HopHopQuest.Nav
local function report() return table.concat(UI.RoutingReport.Lines(), "\\n") end
${script}`,
	}).emitted;
}

const lineWith = (text, needle) => text.split('\n').find((l) => l.includes(needle));

test('a Next stop trip reads as a trip with its age, not as the player\'s own waypoint', () => {
	const [out] = run(`
		uistub.setGuide(uistub.elwynn, 3)
		local t = N.SetTarget(1429, 50, 50, "The Barrens")
		N.StartTrip(t, "The Barrens", "Next stop")
		emit({ text = report(), arrow = UI.Report.Details().lines })`);
	assert.ok(lineWith(out.text, 'Arrow source:').includes('a trip: Next stop to The Barrens'), out.text);
	assert.ok(lineWith(out.text, 'Arrow chain 2').includes('a trip: Next stop to The Barrens'), out.text);
	assert.ok(lineWith(out.text, 'Arrow chain 2').includes('THE ARROW FOLLOWS THIS'));
	assert.ok(!lineWith(out.text, 'Arrow chain 5').includes('THE ARROW FOLLOWS THIS'), 'the guide\'s goal does not lead');
	assert.ok(lineWith(out.text, 'Trip: Next stop to The Barrens'), out.text);
	assert.ok(lineWith(out.text, 'Arrow:').includes('a trip: Next stop to The Barrens'), 'the bug report\'s Arrow line names the trip too');
	assert.ok(!lineWith(out.text, 'Arrow:').includes('your own waypoint'));
});

// uistub's Engine is a fake with no RoutingState: this is one with the objective arrow off.
const STATE = `
local state = { reorder = { on = false, live = 3, take = 20, switch = 30, release = 5 },
	aim = { on = false, limit = 15, trigger = 3, release = 1.5, margin = 1.3, free = 3 }, arrowFrom = "guide" }
HopHopQuest.Engine.RoutingState = function() return state end
`;

test('"Arrow follows" names the trip or the point that holds the arrow, not the guide\'s own goal', () => {
	const [out] = run(`
		uistub.setGuide(uistub.elwynn, 3)
		${STATE}
		local guide = report()
		local t = N.SetTarget(1429, 50, 50, "The Barrens")
		N.StartTrip(t, "The Barrens", "Next stop")
		local trip = report()
		N.EndTrip()
		local own = N.SetTarget(1429, 60, 60, "Spot")
		own.mine = true
		emit({ guide = guide, trip = trip, own = report() })`);
	assert.equal(lineWith(out.guide, 'Arrow follows:'), "Arrow follows: the guide's own next goal");
	assert.equal(lineWith(out.trip, 'Arrow follows:'), 'Arrow follows: a trip: Next stop to The Barrens');
	assert.equal(lineWith(out.own, 'Arrow follows:'), 'Arrow follows: your own waypoint (a point you picked)');
});

test('a point the player picked reads as their own waypoint, with the guide\'s own goal and its distance beside it', () => {
	const [out] = run(`
		uistub.setGuide(uistub.elwynn, 3)
		local guide = report()
		local t = N.SetTarget(1429, 50, 50, "Spot")
		t.mine = true
		emit({ guide = guide, own = report() })`);
	assert.ok(lineWith(out.guide, 'Guide goal: step 3 goal 3'), out.guide);
	assert.ok(lineWith(out.guide, 'Arrow chain 5').includes('step 3 goal 3'), out.guide);
	assert.ok(!out.guide.includes('THE ARROW FOLLOWS THIS'), 'no link holds the arrow when the guide has none');
	assert.ok(lineWith(out.own, 'Arrow source:').includes('your own waypoint'), out.own);
	assert.ok(lineWith(out.own, 'The arrow is NOT on the guide'), out.own);
});

test('the arrow log lists each change with its time and the event it followed', () => {
	const [out] = run(`
		uistub.setGuide(uistub.elwynn, 3)
		local AL = N.ArrowLog
		AL.Clear()
		local t = N.SetTarget(1429, 50, 50, "The Barrens")
		N.StartTrip(t, "The Barrens", "Next stop")
		stub.advance(30)
		N.EndTrip(true)
		stub.advance(1)
		emit({ n = #AL.Entries(), text = report(), first = AL.Entries()[1].source })`);
	assert.ok(out.n >= 2, `${out.n} entries`);
	assert.equal(out.first, 'trip', 'the point set for a trip is logged as the trip');
	const log = out.text.split('\n').filter((l) => l.startsWith('  ') && l.includes('because'));
	assert.ok(log.some((l) => l.includes('a trip started: Next stop to The Barrens')), out.text);
	assert.ok(log.some((l) => l.includes('the trip ended')), out.text);
});

test('Next stop: the report lists every place with its numbers, the winner and the reason each one lost', () => {
	const [out] = run(`
		uistub.setGuide(uistub.elwynn, 3)
		local NS, Log = HopHopQuest.NextStop, HopHopQuest.NextStopLog
		local here = { id = "hub:1:1", kind = "hub", name = "Razor Hill", zone = "Durotar", tripSecs = 0, quests = { { xp = 3, secs = 240 } } }
		local zone = { id = "zone:2", kind = "zone", name = "The Barrens", zone = "The Barrens", tripSecs = 505, quests = { { xp = 15, secs = 240, id = 7101 }, { xp = 15, secs = 240, id = 7102 } } }
		local near = { id = "hub:1:2", kind = "hub", name = "Sen'jin Village", zone = "Durotar", tripSecs = 120, quests = { { xp = 2, secs = 240 } } }
		local dungeon = { id = "dungeon:rfc", kind = "dungeon", name = "Ragefire Chasm", zone = "Orgrimmar", tripSecs = 300, quests = { { xp = 20, secs = 2400 } } }
		local empty = { id = "zone:3", kind = "zone", name = "Mulgore", zone = "Mulgore", tripSecs = 900, quests = {} }
		local places = { here, zone, near, dungeon, empty }
		local state = { level = 12, group = 1, dungeons = "skip", here = here }
		local r = NS.Rank(state, places)
		Log.Look("card shown", { level = 12, group = 1, dungeons = "skip", here = here, places = places, ranking = r, guideSecs = 400 }, true)
		emit({ text = report(), top = r.top.place.name })`);
	assert.equal(out.top, 'The Barrens');
	const t = out.text;
	assert.ok(lineWith(t, 'Next stop latest look:').includes('card shown'), t);
	assert.ok(lineWith(t, 'Next stop guide check:').includes('400 s away'), t);
	assert.ok(lineWith(t, 'Next stop weighed when the card showed').includes('standing at Razor Hill'), t);
	const rows = t.split('\n').filter((l) => /^ {2}\d+\. /.test(l));
	assert.equal(rows.length, 3, 'the hub, the zone and the near hub are ranked');
	assert.ok(rows[0].includes('The Barrens (zone') && rows[0].includes('chosen'), rows[0]);
	assert.ok(rows[0].includes('trip 505 s + work 480 s'), rows[0]);
	assert.ok(rows[0].includes('2 quests · quests 7101, 7102 · 30.0% of a level'), 'the quest ids of a zone or hub are named: ' + rows[0]);
	assert.ok(!rows.some((l) => l.includes('Razor Hill') && l.includes(' · quests ')), 'a quest with no id names none');
	assert.ok(rows.some((l) => l.includes('Razor Hill') && l.includes('stay:')), t);
	assert.ok(rows.some((l) => l.includes("Sen'jin Village") && l.includes('lost:')), t);
	assert.ok(lineWith(t, 'Left out, dungeons: Ragefire Chasm').includes('needs a group of 3 (you are 1)'), t);
	assert.ok(lineWith(t, 'Left out, no quest pays XP').includes('Mulgore'), t);
});

test('Next stop: with nothing logged, the report says no look yet; a latest look that stopped early says why', () => {
	const [out] = run(`
		uistub.setGuide(uistub.elwynn, 3)
		local first = report()
		HopHopQuest.NextStopLog.Look("no card: the guide has work here", { guideSecs = 20 })
		emit({ first = first, second = report() })`);
	assert.ok(lineWith(out.first, 'Next stop looks:').includes('none yet'), out.first);
	assert.ok(lineWith(out.second, 'Next stop latest look:').includes('the guide has work here'), out.second);
	assert.ok(lineWith(out.second, 'Next stop guide check:').includes('20 s away'), out.second);
});

test('a section that fails is named in the report and the rest still print', () => {
	const [out] = run(`
		uistub.setGuide(uistub.elwynn, 3)
		UI.RoutingReport.AddSection("broken", function() error("boom") end, "before")
		emit(report())`);
	assert.ok(/Section broken failed: .*boom/.test(out), out);
	assert.ok(out.includes('Routing settings:'), 'the settings still print');
});

test('the report keeps the player\'s name out of the new lines too', () => {
	const [out] = run(`
		uistub.setGuide(uistub.elwynn, 3)
		UnitName = function(unit) if unit == "player" then return "Testchar" end end
		local t = N.SetTarget(1429, 50, 50, "Walk to Testchar")
		N.StartTrip(t, "Testchar's camp", "Next stop")
		UI.ShowRoutingReport()
		emit(HopHopQuestCopy.ScrollBox and HopHopQuestCopy.ScrollBox:GetText() or HopHopQuestCopy.Box:GetText())`);
	assert.ok(!out.toLowerCase().includes('testchar'), out);
	assert.ok(out.includes('<character>'), out);
});

test('the pace lines give the XP rate, the session and the guide\'s pace numbers', () => {
	const [out] = run(`
		uistub.setGuide(uistub.elwynn, 3)
		HopHopQuest.QoL = HopHopQuest.QoL or {}
		HopHopQuest.QoL.GetXPStats = function()
			return { level = 12, percent = 45.2, rollingRate = 23400, sessionRate = 19800, timeToLevel = 600, restedPercent = 0,
				sessionSeconds = 2280, sessionXP = 12000, sessionQuests = 12, sessionKills = 87, levelSeconds = 370, avgKillXP = 120.4, avgQuestXP = 410 }
		end
		HopHopQuest.Levels.Pace = function() return { target = 17, step = 58, reach = 15.3, bars = 34, short = 1.7, xp = 5400, kind = "goal", live = 55 } end
		emit(report())`);
	assert.ok(lineWith(out, 'Level pace:').includes('level 12, 45.2% into it'), out);
	assert.ok(lineWith(out, 'Level pace:').includes('23400 XP/h now, 19800 for the session'), out);
	assert.ok(lineWith(out, 'Session:').includes('12 quests') && lineWith(out, 'Session:').includes('87 kills'), out);
	assert.ok(lineWith(out, 'Averages:').includes('a kill pays 120 XP'), out);
	assert.ok(lineWith(out, 'Guide pace numbers:').includes('target level 17 at step 58'), out);
	assert.ok(lineWith(out, 'Guide pace numbers:').includes('1.70 levels short (34 bars, 5400 XP)'), out);
	assert.ok(lineWith(out, 'Autopilot: '), out);
	assert.ok(lineWith(out, 'Route advice: off'), out);
});

test('RouteAdvice.Why names the rule that keeps an entry from drawing advice, and the judge agrees with it', () => {
	const [out] = run(`
		local RA = HopHopQuest.RouteAdvice
		local cases = {
			{ kind = "off", seconds = 100, age = 9999 },
			{ kind = "off", seconds = 500, age = 9999 },
			{ kind = "off", seconds = 500, age = 9999, ready = true },
			{ kind = "off", seconds = 500, age = 10 },
			{ kind = "off", seconds = 500, age = 9999, kept = true },
			{ kind = "off", seconds = nil, age = 9999 },
			{ kind = "missed", seconds = 900, needed = true },
			{ kind = "missed", seconds = 900 },
			{ kind = "listed", age = 9999, progress = 0.8 },
			{ kind = "listed", age = 9999, progress = 0.1 },
			{ kind = "missed", seconds = 30 },
			{ kind = "missed", seconds = 120 },
			{ kind = "off", seconds = 300, age = 9999, pct = 5 },
		}
		local res = {}
		for i, e in ipairs(cases) do
			e.quest = i
			res[i] = { why = RA.Why(e, 10) or false, judged = #RA.Judge({ e }, 10) }
		end
		emit(res)`);
	const why = out.map((r) => r.why);
	assert.deepEqual(why, ['its detour is within the limit', false, 'finished: it is handed in, never abandoned', 'taken less than 600 s ago',
		'you chose Keep it', 'no detour measured', 'its giver is far: leaving it needs no card', 'its giver is far: leaving it needs no card',
		'more than half done', false, false, 'its giver is not close and not far', 'it pays for its detour']);
	assert.deepEqual(out.map((r) => r.judged), [0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0], 'advice is due exactly where there is no reason against it');
});

test('/hophopquest routing clear forgets the arrow log, Next stop\'s looks and the Engine\'s history, and nothing else', () => {
	const [out] = run(`
		uistub.setGuide(uistub.elwynn, 3)
		local cleared = 0
		HopHopQuest.Engine.ClearRoutingHistory = function() cleared = cleared + 1 end
		local AL = N.ArrowLog
		local t = N.SetTarget(1429, 50, 50, "The Barrens")
		N.StartTrip(t, "The Barrens", "Next stop")
		stub.advance(1)
		HopHopQuest.NextStopLog.Look("card shown", { level = 12 }, true)
		HopHopQuest.Set("behavior.stepReorder", true)
		local before = { log = #AL.Entries(), last = HopHopQuest.NextStopLog.Last() ~= nil, shown = HopHopQuest.NextStopLog.Shown() ~= nil }
		HopHopQuest.RunCommand("routing clear")
		-- It asks first: nothing goes until Clear is pressed.
		local asked = { shown = HopHopQuestModal:IsShown(), log = #AL.Entries() }
		stub.mouseClick(HopHopQuestModal.Box.Action, {})
		stub.advance(1)
		emit({ before = before, asked = asked, log = #AL.Entries(), last = HopHopQuest.NextStopLog.Last() == nil, shown = HopHopQuest.NextStopLog.Shown() == nil,
			cleared = cleared, trip = N.Trip() ~= nil, setting = HopHopQuest.Get("behavior.stepReorder"), copyShown = HopHopQuestCopy ~= nil and HopHopQuestCopy:IsShown() })`);
	assert.ok(out.before.log >= 1 && out.before.last && out.before.shown, 'there was history to clear');
	assert.deepEqual(out.asked, { shown: true, log: out.before.log }, 'the dialog asks before anything is cleared');
	assert.deepEqual([out.log, out.last, out.shown, out.cleared], [0, true, true, 1]);
	assert.equal(out.trip, true, 'the trip the arrow is on stays');
	assert.equal(out.setting, true, 'settings stay');
	assert.notEqual(out.copyShown, true, 'clearing opens no window');
});

test('a section can register a clearer of its own, and a clearer that fails is named while the rest run', () => {
	const [out] = run(`
		uistub.setGuide(uistub.elwynn, 3)
		local RR = UI.RoutingReport
		local ran = {}
		RR.AddClearer("mine", function() ran[#ran + 1] = "mine" end)
		RR.AddClearer("broken", function() error("boom") end)
		RR.AddClearer("last", function() ran[#ran + 1] = "last" end)
		local said = {}
		local print = HopHopQuest.Print
		HopHopQuest.Print = function(...) said[#said + 1] = table.concat({ ... }, " ") end
		local n = RR.Clear()
		HopHopQuest.Print = print
		emit({ n = n, ran = ran, said = said })`);
	assert.deepEqual(out.ran, ['mine', 'last']);
	assert.ok(out.said.some((l) => l.includes('Routing report cleared')), JSON.stringify(out.said));
	assert.ok(out.said.some((l) => l.includes('Not cleared: broken')), JSON.stringify(out.said));
});

test('the guide window\'s menu has a Clear routing report row next to Copy routing report', () => {
	const [out] = run(`
		uistub.setGuide(uistub.elwynn, 3)
		HopHopQuest.Set("fork.menuGroups", false) -- the flat list: the folded menu keeps these rows under Tools
		local W = HopHopQuest.Widgets
		local got
		local show = W.ShowMenu
		W.ShowMenu = function(_, items) got = items end
		GF.OpenMenu(GF.menuButton)
		W.ShowMenu = show
		local copy, clear
		for i, it in ipairs(got) do
			if it.text == "Copy routing report" then copy = i end
			if it.text == "Clear routing report" then clear = i end
		end
		local AL = N.ArrowLog
		N.SetTarget(1429, 50, 50, "Camp")
		stub.advance(1)
		local had = #AL.Entries()
		got[clear].onClick()
		local asked = HopHopQuestModal:IsShown()
		stub.mouseClick(HopHopQuestModal.Box.Cancel, {})
		local kept = #AL.Entries()
		emit({ copy = copy, clear = clear, enabled = clear and got[clear].disabled ~= true, tip = clear and got[clear].tip ~= nil,
			danger = clear and got[clear].color == "danger", asked = asked, had = had, kept = kept })`);
	assert.equal(Math.abs(out.clear - out.copy), 1, 'the two rows stand together (the menu sorts its rows by name)');
	assert.equal(out.danger, true, 'the row reads as one that removes something, as the resets do');
	assert.equal(out.asked, true, 'the row asks first');
	assert.ok(out.had >= 1 && out.kept === out.had, 'Keep it clears nothing');
	assert.equal(out.enabled, true);
	assert.equal(out.tip, true);
});

test('the guide order section says whether the order is on and lists the guides it moved', () => {
	const [out] = run(`
		uistub.setGuide(uistub.elwynn, 3)
		local before = report()
		HopHopQuest.GuideOrder.Apply({ id = "forever/none" }, {})
		emit({ text = before })`);
	assert.ok(lineWith(out.text, 'HopHopQuest Plus guide: on'), out.text);
	assert.ok(lineWith(out.text, 'applied to no guide when the guides were read in'), out.text);
});

test('the guide order section shows the saving for the guide in use only', () => {
	const [out] = run(`
		uistub.setGuide(uistub.elwynn, 3)
		HopHopQuest.GuideOrder.Moved = function() return { { id = "other/guide", runs = 1, seconds = 526 }, { id = "this/guide", runs = 2, seconds = 90 } } end
		HopHopQuest.Engine.GetGuide = function() return { id = "this/guide" } end
		emit({ text = report() })`);
	assert.ok(lineWith(out.text, 'applied to 2 guide(s) when the guides were read in'), out.text);
	assert.ok(lineWith(out.text, 'Guide order, this guide: 2 run(s) moved, about 90 s'), out.text);
	assert.ok(lineWith(out.text, 'Guide order, applied at load: other/guide, 1 run(s) moved'), out.text);
	assert.ok(!out.text.includes('526'), out.text);
});
