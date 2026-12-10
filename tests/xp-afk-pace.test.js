'use strict';

// XP per hour does not count time the game flags you AFK (addon/HopHopQuest/QoL/XP.lua, the pace clock):
// a break at the desk costs the pace nothing. Level seconds (play time) keep the real clock.

const test = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

function run(script) {
	const [out] = runAddon({
		stubs: ['stub_qol.lua'],
		before: 'stub.qol.level = 12',
		addons: [{ name: 'HopHopQuest', files: ['Core/Init.lua', 'Core/Compat.lua', 'Theme/Theme.xml', 'QoL/QoL.xml'] }],
		login: true,
		script: String.raw`
local afk = false
UnitIsAFK = function() return afk end
local function setAfk(v) afk = v; stub.fire("PLAYER_FLAGS_CHANGED", "player") end
local XP = HopHopQuest.QoL.XP
XP.ResetSession()
${script}`,
	}).emitted;
	return out;
}

test('ten minutes of play and ten minutes AFK read as ten minutes of play', () => {
	const st = run(`
stub.advance(300)
stub.qol.gainXP(100)
setAfk(true)
stub.advance(600)
setAfk(false)
stub.advance(300)
stub.qol.gainXP(100)
local s = XP.GetStats()
emit({ seconds = s.sessionSeconds, rate = s.sessionRate, xp = s.sessionXP, level = s.levelSeconds })`);
	assert.equal(Math.round(st.seconds), 600);
	assert.equal(Math.round(st.rate), 1200); // 200 XP in 10 minutes
	assert.equal(Math.round(st.level), 1200, 'play time at the level keeps the real clock');
});

test('time still AFK is left out too, before the player comes back', () => {
	const st = run(`
stub.advance(120)
stub.qol.gainXP(60)
setAfk(true)
stub.advance(1800)
local s = XP.GetStats()
emit({ seconds = s.sessionSeconds, rolling = s.rollingRate })`);
	assert.equal(Math.round(st.seconds), 120);
	assert.equal(Math.round(st.rolling), 1800); // 60 XP in 2 minutes, not in 32
});

test('with no AFK flag the clock is the real one', () => {
	const st = run(`
stub.advance(600)
stub.qol.gainXP(100)
local s = XP.GetStats()
emit({ seconds = s.sessionSeconds })`);
	assert.equal(Math.round(st.seconds), 600);
});
