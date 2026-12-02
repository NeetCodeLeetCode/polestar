-- What the simulated arrow player (tests/lua/arrow_player.lua) knows of the world's travel, from the shipped travel
-- data (addon/Polestar/Nav/TravelData.lua) read as data only, and what a character carries: its spell book and its
-- cooldowns. The ways themselves (walk, flight, boat, zeppelin, Hearthstone, class teleport) are the addon's own
-- travel planner's (Polestar.Nav, Nav/Travel.lua): the player asks it for the route to the arrow's place and rides what
-- it leads, so the sim has no copy of its rules.
--
--   SIM_TRAVEL.load(path)               -> true when the data was read
--   SIM_TRAVEL.zones()                  -> { [uiMapID] = frame } of the maps the era frames do not hold
--   SIM_TRAVEL.inn(name, area)          -> { c, wx, wy, map, x, y, f } of the inn a name names, or nil
--   SIM_TRAVEL.innNear(c, a, b, r)      -> the inn nearest (c, a, b) within r yards, or nil
--   SIM_TRAVEL.node(id)                 -> the flight master with that id
--   SIM_TRAVEL.nodeNear(c, a, b, faction) -> the flight master of the faction within NEAR yards of (c, a, b), or nil
--   SIM_TRAVEL.book(class, faction, level) -> the spell IDs of the travel spells the class knows at that level
--   SIM_TRAVEL.COOLDOWN                 -> { [spell or item] = seconds } of what the client tells as a base cooldown
SIM_TRAVEL = SIM_TRAVEL or {}
local T = SIM_TRAVEL

T.NEAR = 300 -- yards: how far a flight master may be from the player who learns its path
T.HEARTHSTONE, T.HEARTHSTONE_SPELL = 6948, 8690
-- The cooldowns the client tells (Classic Era, wowhead.com/classic): the Hearthstone one hour, Astral Recall 15
-- minutes (apart from the Hearthstone's). A mage's city teleports and Teleport: Moonglade have none.
T.COOLDOWN = { [6948] = 3600, [8690] = 3600, [556] = 900 }
-- The travel spells of a class, learned at a level (Classic Era: Teleport: Moonglade 10, a mage's city teleports 20,
-- Astral Recall 30). The city teleports a mage has are its faction's three (3561 Stormwind, 3562 Ironforge, 3565
-- Darnassus; 3563 Undercity, 3566 Thunder Bluff, 3567 Orgrimmar).
T.SPELLBOOK = {
	DRUID = { { 10, { 18960 } } },
	SHAMAN = { { 30, { 556 } } },
	MAGE = { { 20, "city" } },
}
T.CITY_TELEPORTS = { Alliance = { 3561, 3562, 3565 }, Horde = { 3563, 3566, 3567 } }

local data, nodes, inns

local function hypot(a, b) return (a * a + b * b) ^ 0.5 end

function T.load(path)
	if data ~= nil then return data ~= false end
	data = false
	local chunk = path and loadfile(path)
	if not chunk then return false end
	-- Every Nav.Register* call of the file is kept by its name (RegisterTravelData, RegisterCrossings, ...).
	local calls = {}
	local nav = setmetatable({}, { __index = function(_, k) return function(t) calls[k] = t end end })
	pcall(chunk, "Polestar", { Nav = nav })
	local got = calls.RegisterTravelData
	if type(got) ~= "table" then return false end
	got.zones = calls.RegisterCrossings and calls.RegisterCrossings.zones
	data, nodes, inns = got, {}, {}
	for _, n in ipairs(got.taxi or {}) do
		nodes[n[1]] = { id = n[1], c = n[2], wx = n[3], wy = n[4], map = n[5], x = n[6], y = n[7], mask = n[8] }
	end
	for _, inn in ipairs(got.inns or {}) do
		for _, name in ipairs(inn.names or {}) do inns[name] = inn end
		if inn.area then inns["area:" .. inn.area] = inn end
	end
	return true
end

function T.zones()
	return data and data.zones or {}
end

local function serves(n, faction)
	local bit = faction == "Horde" and 2 or 1
	return n.mask == nil or n.mask == 3 or n.mask == bit
end

-- The flight master nearest (c, a, b) that serves the faction, within NEAR yards.
function T.nodeNear(c, a, b, faction)
	local best, bd
	for _, n in pairs(nodes or {}) do
		if n.c == c and serves(n, faction) then
			local d = hypot(n.wx - a, n.wy - b)
			if not bd or d < bd then best, bd = n, d end
		end
	end
	if best and bd <= T.NEAR then return best end
	return nil
end

function T.inn(name, area)
	if not inns then return nil end
	return (area and inns["area:" .. area]) or (name and (inns[name] or inns[(name:gsub("^The ", ""))])) or nil
end

-- The inn nearest (c, a, b) within r yards, or nil.
function T.innNear(c, a, b, r)
	local best, bd
	for _, inn in ipairs(data and data.inns or {}) do
		if inn.c == c and inn.wx then
			local d = hypot(inn.wx - a, inn.wy - b)
			if d <= r and (not bd or d < bd) then best, bd = inn, d end
		end
	end
	return best
end

function T.node(id)
	return nodes and nodes[id]
end

-- The continents the flight masters stand on: the flight maps the character has seen, as far as the sim goes (it
-- knows exactly which paths it has, so the planner is told none is a maybe).
function T.continents()
	local out = {}
	for _, n in pairs(nodes or {}) do out[n.c] = true end
	return out
end

-- The travel spells a class of a faction knows at a level.
function T.book(class, faction, level)
	local out = {}
	for _, row in ipairs(T.SPELLBOOK[tostring(class or ""):upper()] or {}) do
		if level >= row[1] then
			for _, id in ipairs(row[2] == "city" and T.CITY_TELEPORTS[faction] or row[2]) do out[#out + 1] = id end
		end
	end
	return out
end
