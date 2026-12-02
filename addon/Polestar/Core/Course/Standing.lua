-- Standing: the one answer to "does this guide still fit the character". The level facts of a guide were read in
-- several places, each with its own threshold (the starting-guide pick, the Next stop card, the route choice); they
-- read them here now, and the routing report prints what this says.
--
--   Standing.Level(g, player, E, G) -> state, lo, top      E, G: the Engine and the guide registry (default: the addon's)
--       state  "ahead"     the guide starts more than Standing.AHEAD levels above the character
--              "in"        the character is in the guide's range, below its top level
--              "top"       the character is at the guide's top level: its last quests still fit
--              "past"      the character is above the guide's top level, not yet outgrown
--              "outgrown"  Engine.Outgrown: the guide is behind the character (a class guide waits for its spells)
--       lo, top  the guide's levels for the character's faction (nil without a range)
--   Standing.Fits(state) -> bool     "in" or "top": the guide is the plan, and its zone comes first (Next stop)
--   Standing.Behind(state) -> bool   "past" or "outgrown": the guide for the level is weighed against it
--       Every reader of a guide's level asks these two, so no level falls between them (the routing review of
--       2026-12-02, finding 5: at the top level neither rule held).
--   Standing.InReach(g, player, E, G) -> bool    the guide may start a character: not "ahead", not "outgrown"
--   Standing.Leads(g, player, wp, zone, E) -> fits, code
--       Whether the guide leads on here: it is not outgrown and its arrow `wp` (a waypoint with a map) is in the zone
--       the player stands in. code: "fits", "outgrown", "elsewhere" (the arrow is in another zone), "nothing" (no arrow)
--   Standing.Now() -> { guide, state, lo, top, level, code } | nil
--       The open guide's standing for the routing report: the level facts and whether it leads on here.
--
-- Game reads happen in the callers and in Engine.Outgrown; the rules are plain numbers and words. No writes.

local ADDON, ns = ...
local Course = ns.Course
local ipairs = ipairs

local Standing = {}
Course.Standing = Standing

Standing.AHEAD = 1 -- a guide may start this many levels above the character (Reroute's reach)

function Standing.Level(g, player, E, G)
	local lo, top = (G or ns.Guides).Levels(g, player.faction)
	local level = player.level or 1
	if (E or ns.Engine).Outgrown(g, player) then return "outgrown", lo, top end
	if lo and lo > level + Standing.AHEAD then return "ahead", lo, top end
	if top and level > top then return "past", lo, top end
	if top and level == top then return "top", lo, top end
	return "in", lo, top
end

function Standing.Fits(state) return state == "in" or state == "top" end
function Standing.Behind(state) return state == "past" or state == "outgrown" end

function Standing.InReach(g, player, E, G)
	local state = Standing.Level(g, player, E, G)
	return state ~= "ahead" and state ~= "outgrown"
end

function Standing.Leads(g, player, wp, zone, E)
	if not (g and wp and wp.map) then return false, "nothing" end
	if (E or ns.Engine).Outgrown(g, player) then return false, "outgrown" end
	if zone ~= nil and Standing.ZoneOf(wp.map) == zone then return true, "fits" end
	return false, "elsewhere"
end

-- The zone a map is in: the map, or the zone above a cave, a town or another micro map (Compat.GetUnitZone's climb).
function Standing.ZoneOf(map)
	for _ = 1, 12 do
		local info = C_Map and C_Map.GetMapInfo and C_Map.GetMapInfo(map)
		if not info or (info.mapType or 3) <= 3 or not info.parentMapID or info.parentMapID == 0 then break end
		map = info.parentMapID
	end
	return map
end

function Standing.Now()
	local E, C = ns.Engine, ns.Compat
	local g = E and E.Outgrown and E.GetGuide and E.GetGuide()
	if not g then return nil end
	local player = C.GetPlayerInfo()
	local state, lo, top = Standing.Level(g, player)
	local _, code = Standing.Leads(g, player, E.GetWaypoint and E.GetWaypoint(), C.GetUnitZone and C.GetUnitZone("player"))
	return { guide = g.id, state = state, lo = lo, top = top, level = player.level, code = code }
end
