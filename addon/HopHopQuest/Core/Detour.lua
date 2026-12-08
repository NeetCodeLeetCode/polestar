-- The modified route (fork, switch fork.onTheWayToast): whether the arrow leads off the guide's own next stop, to a
-- line it took on the way (Core/OnTheWay.lua), in a way the player can see. One source of truth for the words that say
-- so: the guide window's strip (UI/RouteStrip.lua) and the toast's edge (UI/OnTheWayToast.lua), which wear the theme's
-- `detour` token. It reads Engine.HeldLine(); it writes nothing but its own cache. The colour of the arrow, the dotted
-- lines and the list's stripe is not decided here: it follows what the arrow is on (Core/Course/Colour.lua).
--
-- The window always names where the arrow leads (Detour.Line): a line of any size, so the arrow never points at
-- something the window does not say. A line the arrow lets go stays said Detour.HOLD seconds, so lines taken one
-- after the other read as one modified route and the strip does not blink.
--
--   Detour.Line() -> d | nil      the On the way record (Core/OnTheWay.lua) of the line the arrow leads to, of any
--                                 size, or nil: what the window's strip says
--   Detour.Clear()                the player ended it (Skip): no hold
--   event DETOUR_CHANGED          the said line came, changed or went

local ADDON, ns = ...

local Detour = {}
ns.Detour = Detour

Detour.HOLD = 2 -- seconds a line the arrow let go stays said

local shown, goneAt, shownKey, pending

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

function Detour.Line() return read() end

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
