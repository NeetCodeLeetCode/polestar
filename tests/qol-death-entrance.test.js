'use strict';
// Death helper dungeon entrance floor (addon/HopHopQuest/QoL/Death.lua):
// #6210: releasing outside a dungeon whose entrance sits inside a cave or below
// ground level must preserve entrance.z on Death.EntranceOf, advice.corpseZ,
// and the Nav.Hold target.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { runAddon } = require('./helpers/lua');

test('#6210: Death.Update passes dungeon entrance.z through to Nav.Hold', () => {
	const [out] = runAddon({
		stubs: ['stub_world.lua'],
		addons: ['HopHopQuest'],
		login: true,
		script: `
local inInstance, instanceID, ghost = true, 2974, false
HopHopQuest.Compat.IsInInstance = function()
	if inInstance then return true, "party" end
	return false, "none"
end
HopHopQuest.Compat.GetInstanceMapID = function() return inInstance and instanceID or nil end
GetInstanceInfo = function() return inInstance and "Blackmaw Hold" or nil end
UnitIsGhost = function() return ghost end
UnitIsDeadOrGhost = function() return ghost end
C_DeathInfo = { GetCorpseMapPosition = function() return nil end }
HopHopQuest.Compat.MapToWorld = function(m, px, py)
	if m == 1447 then return 1, (px or 0) * 10, (py or 0) * 10 end
end
HopHopQuest.Compat.GetPlayerWorldPosition = function() return 1, 544, 240 end
HopHopQuest.Compat.GetPlayerInfo = function() return { level = 59 } end

local C = HopHopQuest.Codex
C.IsLoaded = function() return true end
C.Each = function(kind, fn) if kind == "instance" then fn("blackmaw-hold") end end
C.Instance = function(key)
	if key == "blackmaw-hold" then
		return { name = "Blackmaw Hold", map = 2974, entrance = { map = 1447, x = 35, y = 23.5, z = 166 } }
	end
end

local held
HopHopQuest.Nav.Hold = function(map, x, y, label, f, z)
	held = { map = map, x = x, y = y, label = label, f = f, z = z }
	return true
end

stub.fire("PLAYER_DEAD")
inInstance, ghost = false, true
local advice = HopHopQuest.QoL.Death.Update()
local em, ex, ey, ename, ez = HopHopQuest.QoL.Death.EntranceOf(2974)
emit({
	entrance = { map = em, x = ex, y = ey, name = ename, z = ez },
	corpseZ = advice and advice.corpseZ,
	held = held,
})
`,
	}).emitted;
	assert.deepEqual(out.entrance, { map: 1447, x: 35, y: 23.5, name: 'Blackmaw Hold', z: 166 });
	assert.equal(out.corpseZ, 166);
	assert.deepEqual(out.held, { map: 1447, x: 35, y: 23.5, label: 'Blackmaw Hold (your corpse is inside)', z: 166 });
});

test('#6868: Death.Update uses instance entrance even when GetCorpseMapPosition returns a cross-border point', () => {
	const [out] = runAddon({
		stubs: ['stub_world.lua'],
		addons: ['HopHopQuest'],
		login: true,
		script: `
local inInstance, instanceID, ghost = true, 2974, false
HopHopQuest.Compat.IsInInstance = function()
	if inInstance then return true, "party" end
	return false, "none"
end
HopHopQuest.Compat.GetInstanceMapID = function() return inInstance and instanceID or nil end
GetInstanceInfo = function() return inInstance and "Blackmaw Hold" or nil end
UnitIsGhost = function() return ghost end
UnitIsDeadOrGhost = function() return ghost end
-- Client returns an adjacent-zone corpse projection (Winterspring 1452).
C_DeathInfo = { GetCorpseMapPosition = function(map) if map == 1447 then return { x = 0.34, y = 0.24 } end end }
HopHopQuest.Compat.GetPlayerMapPosition = function() return 1447, 0.30, 0.54 end
HopHopQuest.Compat.GetContinentMap = function() return 1414 end
HopHopQuest.Compat.WorldToMap = function(c, wx, wy, m)
	if m == 1414 then return 60, 20 end
end
HopHopQuest.Nav.journey.ZonePoint = function() return 1452, 66.17, 85.56 end
HopHopQuest.Compat.MapToWorld = function(m, px, py)
	if m == 1447 then return 1, (px or 0) * 10, (py or 0) * 10 end
	if m == 1452 then return 1, 9000, 9000 end
end
HopHopQuest.Compat.GetPlayerWorldPosition = function() return 1, 304, 545 end
HopHopQuest.Compat.GetPlayerInfo = function() return { level = 60 } end

local C = HopHopQuest.Codex
C.IsLoaded = function() return true end
C.Each = function(kind, fn) if kind == "instance" then fn("blackmaw-hold") end end
C.Instance = function(key)
	if key == "blackmaw-hold" then
		return { name = "Blackmaw Hold", map = 2974, entrance = { map = 1447, x = 35, y = 23.5, z = 166 } }
	end
end

local held
HopHopQuest.Nav.Hold = function(map, x, y, label, f, z)
	held = { map = map, x = x, y = y, label = label, f = f, z = z }
	return true
end

stub.fire("PLAYER_DEAD")
inInstance, ghost = false, true
local advice = HopHopQuest.QoL.Death.Update()
emit({
	choice = advice and advice.choice,
	map = advice and advice.corpseMap,
	held = held,
})
`,
	}).emitted;
	assert.equal(out.choice, 'corpse');
	assert.equal(out.map, 1447);
	assert.deepEqual(out.held, { map: 1447, x: 35, y: 23.5, label: 'Blackmaw Hold (your corpse is inside)', z: 166 });
});
