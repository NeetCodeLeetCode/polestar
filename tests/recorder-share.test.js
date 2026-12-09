'use strict';
// The client's share flag (addon/HopHopQuest_Recorder/Recorder.lua, docs/RECORDING.md
// "Ack file"): Polestar Client writes HopHopQuestRecorderShare into Ack.lua while
// sharing (on by default there). true turns recording on at login (once, with
// a message) unless the player typed /psrec off; false turns it off; nil (no
// client) leaves the player's choice, so a Recorder on its own stays off.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

function run(share, saved) {
	const [out] = runAddon({
		stubs: ['stub_recorder.lua'],
		before: share === undefined ? '' : `HopHopQuestRecorderShare = ${share}`,
		addons: ['HopHopQuest_Recorder'],
		saved: saved ? { HopHopQuest_Recorder: saved } : undefined,
		login: true,
		script: 'emit({ on = HopHopQuestRecorderDB.enabled == true, optout = HopHopQuestRecorderDB.optout == true, said = table.concat(stub.messages, "\\n") })',
	}).emitted;
	return out;
}

const OFF = 'HopHopQuestRecorderDB = { schema = 2, enabled = false }';
const ON = 'HopHopQuestRecorderDB = { schema = 2, enabled = true }';
// A first login: no SavedVariables at all.
const NONE = 'HopHopQuestRecorderDB = nil';

test('the client sharing turns recording on, once, and says so', () => {
	const out = run('true', OFF);
	assert.equal(out.on, true);
	assert.match(out.said, /on, because sharing is on in Polestar Client\. \/psrec off to stop\./);
	// Already on: nothing to say.
	assert.doesNotMatch(run('true', ON).said, /because sharing is on/);
	assert.equal(run('true', NONE).on, true);
});

test('the client not sharing turns recording off without an opt-out', () => {
	const out = run('false', ON);
	assert.equal(out.on, false);
	assert.equal(out.optout, false);
});

test('/psrec off beats the client; /psrec on clears it', () => {
	const out = run('true', 'HopHopQuestRecorderDB = { schema = 2, enabled = false, optout = true }');
	assert.equal(out.on, false);
	assert.equal(out.optout, true);
	const [after] = runAddon({
		stubs: ['stub_recorder.lua'],
		before: 'HopHopQuestRecorderShare = true',
		addons: ['HopHopQuest_Recorder'],
		saved: { HopHopQuest_Recorder: ON },
		login: true,
		script: `
		local cmd = SlashCmdList.HOPHOPQUESTREC
		cmd("off")
		local off = { on = HopHopQuestRecorderDB.enabled, optout = HopHopQuestRecorderDB.optout }
		cmd("on")
		emit({ off = off, on = HopHopQuestRecorderDB.enabled, optout = HopHopQuestRecorderDB.optout or false })`,
	}).emitted;
	assert.deepEqual(after, { off: { on: false, optout: true }, on: true, optout: false });
});

test('without the client (no flag) the old behaviour holds: off unless /psrec on', () => {
	assert.equal(run(undefined, OFF).on, false);
	assert.equal(run(undefined, ON).on, true);
	assert.equal(run(undefined, NONE).on, false);
});
