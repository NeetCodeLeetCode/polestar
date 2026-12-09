-- Quests that give a free flight (fork data). While the character holds one, its giver flies them to its landing,
-- a taxi node they do not need to know yet. The guides fly there right after the accept ("accept 6281", then
-- "fly Stormwind"). Read by Core/Engine.lua: Skip grey quests and the catch-up keep such a quest for its flight
-- (Own.flightTicket), and a flight to its landing holds as written while the quest is held (Own.unknownLanding).

local ADDON, ns = ...

-- Quest id -> the taxi node its free flight lands at.
local Landings = {
	[6281] = 2, -- Continue to Stormwind: Thor at Sentinel Hill flies the character to Stormwind
	[6342] = 26, -- Flight to Auberdine: Vesprystus in Rut'theran Village flies the character to Auberdine
}

local List = {}

-- The taxi node the free flight of quest `q` lands at, or nil when `q` gives none.
function List.Landing(q)
	return Landings[q]
end

-- Whether a quest the character holds (`holds(q)`) gives a free flight to taxi node `node`.
function List.Holds(node, holds)
	for q, n in pairs(Landings) do
		if n == node and holds(q) then return true end
	end
	return false
end

ns.QuestFlights = List
