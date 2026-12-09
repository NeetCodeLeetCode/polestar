'use strict';
// The quest marker switches (My features) say "marker", never a fixed shape or colour: the default marker is a
// gold sword or bag (qol.markIcon "auto", qol.markColour "quest"), and the player picks both in Questing.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

const IDS = ['killMark', 'killPing', 'plateLoud', 'plateRange'];

test('the quest marker switches do not call the marker a skull or a red one', () => {
	const [out] = runAddon({
		stubs: ['stub_world.lua'],
		addons: ['HopHopQuest'],
		login: true,
		script: `local out = {}
for _, s in ipairs(HopHopQuest.Fork.List()) do out[s.id] = { label = s.label, help = s.help } end
emit(out)`,
	}).emitted;
	for (const id of IDS) {
		const text = `${out[id].label} ${out[id].help}`;
		assert.doesNotMatch(text, /skull/i, `${id} names a skull: ${text}`);
		assert.doesNotMatch(text, /\bred\b/i, `${id} names red: ${text}`);
	}
});
