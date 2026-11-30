-- The modified route (fork, switch fork.onTheWayToast): whether the arrow leads off the guide's own next stop, to a
-- line it took on the way (Core/OnTheWay.lua), in a way the player can see. One source of truth for every cue that
-- says so: the guide window's strip (UI/RouteStrip.lua), the toast's edge (UI/OnTheWayToast.lua) and the arrow's far
-- colour (Nav/Nav.lua, Nav.RGB), which all wear one colour, the theme's `detour` token. It reads Engine.HeldLine();
-- it writes nothing but its own cache.
--
-- Two gates, so the cues do not blink at a pick-up a foot away: a line adds Detour.MIN_SECS seconds of walking or
-- more, and a line the arrow lets go stays said Detour.HOLD seconds, so lines taken one after the other read as one
-- modified route.
--
--   Detour.Active() -> d | nil    the On the way record (Core/OnTheWay.lua) of the line the route leads to, or nil
--   Detour.TintsArrow() -> bool   the arrow's far colour is the detour's: a route is modified and the player has
--                                 not picked an arrow colour of their own (nav.arrowColor)
--   Detour.Clear()                the player ended it (Skip): no hold
--   event DETOUR_CHANGED          the active line came, changed or went

local ADDON, ns = ...

local Detour = {}
ns.Detour = Detour

Detour.MIN_SECS = ns.Bar.FREE_SECS -- seconds of extra walking a line adds at least, as the toast words "right on your way" (Own.AIM_FREE)
Detour.HOLD = 2 -- seconds a line the arrow let go stays said

local shown, goneAt, shownKey, pending

local function keyOf(d)
	return d and (tostring(d.goal) .. "|" .. table.concat(d.stops or {}, "|")) or nil
end

-- The line to say now: the held one when it is big enough, else the one just let go while its hold lasts.
local function read()
	local E = ns.Engine
	local d = ns.Fork and ns.Fork.On("onTheWayToast") and E and E.HeldLine and E.HeldLine() or nil
	if d and (d.secs or 0) >= Detour.MIN_SECS then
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
	local key = keyOf(d)
	if key == shownKey then return end
	shownKey = key
	ns.Fire("DETOUR_CHANGED", d)
end

function Detour.Later(secs)
	if pending then return end
	pending = true
	ns.After(secs, evaluate)
end

function Detour.Active() return read() end

function Detour.TintsArrow()
	return shown ~= nil and type(ns.Get("nav.arrowColor")) ~= "table"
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
		if shown ~= nil or ns.Fork.On("onTheWayToast") then Detour.Later(0.05) end
	end)
end
ns.On("SETTING_CHANGED", function(path)
	if path == "fork.onTheWayToast" then Detour.Later(0.05) end
end)
