-- The modified route (fork, switch fork.onTheWayToast): whether the arrow leads off the guide's own next stop, to a
-- line it took on the way (Core/OnTheWay.lua), in a way the player can see. One source of truth for every cue that
-- says so: the guide window's strip (UI/RouteStrip.lua), the toast's edge (UI/OnTheWayToast.lua) and the arrow's far
-- colour (Nav/Nav.lua, Nav.RGB), which all wear one colour, the theme's `detour` token. It reads Engine.HeldLine();
-- it writes nothing but its own cache.
--
-- The window always names where the arrow leads (Detour.Line): a line of any size, so the arrow never points at
-- something the window does not say. Two gates keep the colour cues from blinking at a pick-up a foot away: the
-- arrow's colour and the toast's edge wear the detour colour only for a line that adds Detour.MIN_SECS seconds of
-- walking or more (Detour.Active), and a line the arrow lets go stays said Detour.HOLD seconds, so lines taken one
-- after the other read as one modified route.
--
--   Detour.Line() -> d | nil      the On the way record (Core/OnTheWay.lua) of the line the arrow leads to, of any
--                                 size, or nil: what the window's strip says
--   Detour.Active() -> d | nil    the same line when it adds Detour.MIN_SECS seconds or more, else nil: the colour cues
--   Detour.TintsArrow() -> bool   the arrow's far colour is the detour's: a route is modified, or the On the way
--                                 list's first row is the line the arrow holds, and the player has not picked an
--                                 arrow colour of their own (nav.arrowColor). The map's dotted trail wears it too
--   Detour.Clear()                the player ended it (Skip): no hold
--   event DETOUR_CHANGED          the active line came, changed or went

local ADDON, ns = ...

local Detour = {}
ns.Detour = Detour

Detour.MIN_SECS = ns.Bar.FREE_SECS -- seconds of extra walking a line adds at least, as the toast words "right on your way" (the arrow reads it too)
Detour.HOLD = 2 -- seconds a line the arrow let go stays said

local shown, goneAt, shownKey, pending, listHeld

local function keyOf(d)
	return d and (tostring(d.goal) .. "|" .. table.concat(d.stops or {}, "|")) or nil
end

-- The line to say now: the held one, else the one just let go while its hold lasts.
local function read()
	local E = ns.Engine
	local d = ns.Fork and ns.Fork.On("onTheWayToast") and E and E.HeldLine and E.HeldLine() or nil
	if d then
		shown, goneAt = d, nil
	elseif shown then
		goneAt = goneAt or GetTime()
		if GetTime() - goneAt >= Detour.HOLD then shown, goneAt = nil, nil end
	end
	return shown
end

local function evaluate()
	pending = false
	local d = read()
	-- A line let go is looked at again when its hold ends.
	if d and goneAt then Detour.Later(Detour.HOLD + 0.1) end
	-- The On the way list's first row is a line the arrow holds (fork.onTheWayList): the same pink, whatever its size,
	-- so the row's stripe, the arrow and the map's dotted trail read as one cue.
	local E = ns.Engine
	listHeld = ns.Fork.On("onTheWayList") and E ~= nil and E.ListHoldsArrow ~= nil and E.ListHoldsArrow() or false
	local key = keyOf(d)
	if listHeld then key = (key or "") .. "|list" end
	if key == shownKey then return end
	shownKey = key
	ns.Fire("DETOUR_CHANGED", d)
end

function Detour.Later(secs)
	if pending then return end
	pending = true
	ns.After(secs, evaluate)
end

function Detour.Line() return read() end

local function big(d) return d ~= nil and (d.secs or 0) >= Detour.MIN_SECS end

function Detour.Active()
	local d = read()
	return big(d) and d or nil
end

function Detour.TintsArrow()
	return (listHeld == true or big(shown)) and type(ns.Get("nav.arrowColor")) ~= "table"
end

function Detour.Clear()
	shown, goneAt = nil, nil
	evaluate()
end

-- The arrow plans inside the events that tell of a line: look a moment later, once.
for _, event in ipairs({ "ON_THE_WAY_TOOK", "ON_THE_WAY_DONE", "WAYPOINT_CHANGED", "STEP_CHANGED", "GUIDE_CHANGED" }) do
	-- Nothing to look at while the switch is off and no line is on show; a switch turned off with a line shown
	-- is seen by the SETTING_CHANGED handler below.
	ns.On(event, function()
		if shown ~= nil or listHeld or ns.Fork.On("onTheWayToast") or ns.Fork.On("onTheWayList") then Detour.Later(0.05) end
	end)
end
ns.On("SETTING_CHANGED", function(path)
	if path == "fork.onTheWayToast" or path == "fork.onTheWayList" then Detour.Later(0.05) end
end)
