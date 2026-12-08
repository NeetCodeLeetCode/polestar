'use strict';
// A heads-up card's buttons say what they do when the pointer rests on them (second UI sweep, 2026-12-03):
// each model entry { label, run, tip } gives its button the label as the title and the tip under it. The Next stop
// card and the Route advice card give every button a tip; an entry with no tip keeps a button with none.
// Against the real Core + Theme + UI manifests and the fakes of tests/lua/stub_ui.lua.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { runAddon } = require('./helpers/lua');

function run(script) {
	return runAddon({
		stubs: ['stub_ui.lua'],
		addons: [{ name: 'HopHopQuest', files: ['Core/Core.xml', 'Theme/Theme.xml', 'UI/UI.xml'] }],
		script: `uistub.install()
stub.login()
local CT = HopHopQuest.UI.ClassToast
-- The lines of the tooltip a hover of button b shows (the title first), or nil
local function hover(b)
	GameTooltip:Hide()
	stub.RunScript(b, "OnEnter")
	local out = GameTooltip:IsShown() and GameTooltip.lines or nil
	stub.RunScript(b, "OnLeave")
	return out
end
${script}`,
	}).emitted;
}

test('each button of a card shows its entry\'s tip, and a button with no tip shows none', () => {
	const [out] = run(`
		local ok = CT.ShowCard({ kind = "tiptest", head = "TEST", title = "A place", giver = "Line",
			act = { label = "Go", tip = "The arrow leads you there.", run = function() end },
			more = { label = "Other", run = function() end },
			off = { label = "Turn these off", tip = "Stops these cards.", run = function() end },
			later = { label = "Later", tip = "Not now.", run = function() end } })
		local c = CT.frame
		emit({ ok = ok, act = hover(c.Act), more = hover(c.More), off = hover(c.Off), later = hover(c.Later) })`);
	assert.equal(out.ok, true);
	for (const [key, title, tip] of [['act', 'Go', 'The arrow leads you there.'], ['off', 'Turn these off', 'Stops these cards.'], ['later', 'Later', 'Not now.']]) {
		assert.ok(out[key], `${key} has a tooltip`);
		assert.deepEqual(out[key], [title, tip], key);
	}
	assert.equal(out.more, undefined, 'an entry with no tip keeps a button with none');
});

test('a card painted again for a model with no tips clears the tips of the one before', () => {
	const [out] = run(`
		CT.ShowCard({ kind = "tiptest", head = "TEST", title = "One", act = { label = "Go", tip = "First.", run = function() end }, later = { label = "Later", tip = "First later.", run = function() end } })
		local c = CT.frame
		local first = hover(c.Act)
		CT.ShowCard({ kind = "tiptest2", head = "TEST", title = "Two", act = { label = "Go", run = function() end } })
		emit({ first = first, act = hover(c.Act), later = hover(c.Later) })`);
	assert.ok(out.first, 'the first card had a tip');
	assert.equal(out.act, undefined);
	assert.equal(out.later, undefined);
});

// The Next stop card and the Route advice card build their entries in one place each: every entry names a tip.
for (const [file, names] of [['NextStopCard.lua', ['act', 'later', 'off']], ['RouteAdviceCard.lua', ['abandon', 'stay', 'take', 'leave']]]) {
	test(`${file}: every button entry carries a tip`, () => {
		const src = fs.readFileSync(path.join(__dirname, '..', 'addon', 'HopHopQuest', 'UI', file), 'utf8');
		const entries = [...src.matchAll(/(?:m\.(?:act|later|off)|local (?:abandon|stay|take|leave)) = \{ label = L\["([^"]+)"\](.*)/g)];
		assert.ok(entries.length >= names.length, `found ${entries.length} entries in ${file}`);
		// "Got it" and the first-login card's choices are plain words that need no tip.
		for (const [, label, rest] of entries) {
			if (['Got it', 'Go on here', 'Choose another guide'].includes(label)) continue;
			assert.ok(/^, tip = L\[/.test(rest), `${file}: the "${label}" button has no tip`);
		}
	});
}

// The "Turn these off" button of the other cards says what it stops and where it comes back.
for (const file of ['SpellCards.lua', 'DungeonToast.lua', 'AuctionBuys.lua', 'LiminalCard.lua']) {
	test(`${file}: every "Turn these off" button carries a tip`, () => {
		const src = fs.readFileSync(path.join(__dirname, '..', 'addon', 'HopHopQuest', 'UI', file), 'utf8');
		const entries = [...src.matchAll(/m\.off = \{ label = L\["Turn these off"\](.*)/g)];
		assert.ok(entries.length >= 1, `found a Turn these off entry in ${file}`);
		for (const [, rest] of entries) assert.ok(/^, tip = L\["Stops the /.test(rest), `${file}: ${rest}`);
	});
}
