'use strict';
// The bank warning (Core/BankWarn.lua, docs/BANK-WARN.md): an item the live step or one of the next three steps
// needs in the bags, left in the bank. Each guide is compiled from the fixture data and played in the real Engine
// against the stub world (tests/helpers/play-guide.js). Item 750 is Tough Wolf Meat.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { playGuide } = require('./helpers/play-guide');

// Lua that replaces the notice banner with a recorder: R.notices is the list of { title, line, seconds }.
const RECORD = `
local BW, R = HopHopQuest.BankWarn, { notices = {} }
HopHopQuest.Nav = HopHopQuest.Nav or {}
HopHopQuest.Nav.alerts = { banner = nil, ShowNotice = function(title, line, seconds) R.notices[#R.notices + 1] = { title = title, line = line, seconds = seconds } end }
local function rowOf(step, goal) return BW.Line(E.GetStepView(step).goals[goal]) end
`;

function play(lines, script, before = '') {
	return playGuide(lines, RECORD + script, before);
}

test('a goal that needs an item the bags lack and the bank holds says so on its row', () => {
	const [out] = play(['step Start', '  task "Go on"', 'step Loot', '  collect 750 x2', 'step Then', '  task "End"'],
		`w.bank[750] = 5
		stub.advance(0.5)
		local before = rowOf(2, 1)
		w.addItem(750, 1)
		stub.advance(0.5)
		local short = rowOf(2, 1)
		w.addItem(750, 1)
		stub.advance(0.5)
		emit({ before = before, short = short, enough = rowOf(2, 1) or false })`);
	assert.equal(out.before, '5 in your bank: take it out first');
	assert.equal(out.short, '5 in your bank: take it out first', 'one in the bags of two: the bank still has what is short');
	assert.equal(out.enough, false, 'two in the bags: nothing to say');
});

test('an item with none in the bank, or a row that is done, says nothing', () => {
	const [out] = play(['step Loot', '  collect 750', 'step Then', '  task "End"'],
		`stub.advance(0.5)
		local none = rowOf(1, 1)
		w.bank[750] = 2
		w.addItem(750, 1)
		stub.advance(0.5)
		emit({ none = none or false, done = rowOf(1, 1) or false })`);
	assert.equal(out.none, false);
	assert.equal(out.done, false, 'the goal is done with the item in the bags');
});

test('the switch off: no row line and no notice', () => {
	const [out] = play(['step Loot', '  collect 750', 'step Then', '  task "End"'],
		`HopHopQuest.Set("fork.bankWarn", false)
		w.bank[750] = 2
		stub.fire("PLAYER_ENTERING_WORLD")
		stub.advance(3)
		emit({ line = rowOf(1, 1) or false, notices = #R.notices })`);
	assert.equal(out.line, false);
	assert.equal(out.notices, 0);
});

test('the window is the live step and the next three steps that apply', () => {
	const lines = ['step A', '  task "a"', 'step B', '  task "b"', 'step C', '  task "c"', 'step D', '  task "d"', 'step E', '  collect 750', 'step F', '  task "f"'];
	const [out] = play(lines, `stub.advance(0.5) emit({ window = BW.Window(), live = E.GetLiveStep() })`);
	assert.deepEqual(out.window, [1, 2, 3, 4]);
	const [far] = play(lines, `w.bank[750] = 1
		stub.advance(3)
		emit({ pending = #BW.Pending(), notices = #R.notices })`);
	assert.equal(far.pending, 0, 'step 5 is the fifth step: not upcoming yet');
	assert.equal(far.notices, 0);
	const [near] = play(['step A', '  task "a"', 'step B', '  task "b"', 'step C', '  task "c"', 'step D', '  collect 750', 'step E', '  task "e"'],
		`w.bank[750] = 1
		stub.advance(3)
		local p = BW.Pending()
		emit({ pending = #p, item = p[1] and p[1].item, step = p[1] and p[1].step, notices = #R.notices })`);
	assert.deepEqual([near.pending, near.item, near.step], [1, 750, 4]);
	assert.equal(near.notices, 1);
});

test('one notice per item: it names the item, never repeats, and comes back after the item left the bank', () => {
	const [out] = play(['step Loot', '  collect 750', 'step Then', '  task "End"'],
		`w.bank[750] = 2
		stub.fire("PLAYER_ENTERING_WORLD")
		stub.advance(3)
		local first = #R.notices
		BW.Check() BW.Check()
		stub.advance(5)
		local again = #R.notices
		w.bank[750] = 0
		BW.Check()
		w.bank[750] = 2
		BW.Check()
		emit({ first = first, again = again, back = #R.notices, title = R.notices[1].title, line = R.notices[1].line, seconds = R.notices[1].seconds })`);
	assert.equal(out.first, 1);
	assert.equal(out.again, 1, 'no repeat');
	assert.equal(out.back, 2, 'told again once the bank held none and holds one again');
	assert.equal(out.title, 'Take it out of your bank');
	assert.match(out.line, /^Tough Wolf Meat is in your bank and the guide needs it soon\.$/);
	assert.equal(out.seconds, 12);
});

test('the notice waits while the player is in combat and shows once it is over', () => {
	const [out] = play(['step Loot', '  collect 750', 'step Then', '  task "End"'],
		`local fight = true
		HopHopQuest.Compat.InCombat = function() return fight end
		w.bank[750] = 2
		stub.fire("PLAYER_ENTERING_WORLD")
		stub.advance(3)
		local during = #R.notices
		fight = false
		stub.advance(12)
		emit({ during = during, after = #R.notices })`);
	assert.equal(out.during, 0);
	assert.equal(out.after, 1);
});

test('with Autopilot on the notice stays quiet and the row line stays', () => {
	const [out] = play(['step Loot', '  collect 750', 'step Then', '  task "End"'],
		`HopHopQuest.Hands.On = function() return true end
		w.bank[750] = 2
		stub.fire("PLAYER_ENTERING_WORLD")
		stub.advance(3)
		emit({ notices = #R.notices, line = rowOf(1, 1) })`);
	assert.equal(out.notices, 0);
	assert.equal(out.line, '2 in your bank: take it out first');
});

test('a deposit goal in the window puts the item in the bank on purpose: no warning for it', () => {
	const [out] = play(['step Bank', '  deposit 750', 'step Loot', '  collect 750', 'step Then', '  task "End"'],
		`w.bank[750] = 2
		w.addItem(750, 1)
		stub.advance(3)
		emit({ pending = #BW.Pending(), notices = #R.notices })`);
	assert.equal(out.pending, 0);
	assert.equal(out.notices, 0);
});

test('the bank as at the last visit holds while the client reports none away from the bank', () => {
	const [out] = play(['step Loot', '  collect 750', 'step Then', '  task "End"'],
		`w.bank[750] = 3
		stub.fire("BANKFRAME_OPENED")
		local open = BW.Banked(750)
		stub.fire("BANKFRAME_CLOSED")
		w.bank[750] = nil
		stub.advance(0.5)
		emit({ open = open, away = BW.Banked(750) })`);
	assert.equal(out.open, 3);
	assert.equal(out.away, 3);
});

test('no step view is built while the bank holds nothing the guide needs, or while the player is on a flight', () => {
	const [out] = play(['step Loot', '  collect 750', 'step Then', '  task "End"'],
		`local views = 0
		local get = E.GetStepView
		E.GetStepView = function(...) views = views + 1 return get(...) end
		stub.fire("PLAYER_ENTERING_WORLD")
		stub.advance(3)
		local empty = views
		w.bank[750] = 2
		w.onTaxi = true
		BW.Check()
		local aloft = views
		w.onTaxi = false
		stub.advance(12)
		emit({ empty = empty, aloft = aloft, landed = views > aloft, notices = #R.notices })`);
	assert.equal(out.empty, 0, 'an empty bank costs no step view');
	assert.equal(out.aloft, 0, 'no step view in the air (a view ranks the goals\' candidates)');
	assert.equal(out.landed, true);
	assert.equal(out.notices, 1, 'told after the landing');
});
