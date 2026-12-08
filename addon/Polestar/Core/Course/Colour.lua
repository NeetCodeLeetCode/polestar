-- The Course's colour (fork, switches fork.onTheWayToast and fork.onTheWayList): one rule that says what the arrow is
-- on, so every surface that wears the On the way pink (the arrow, the map's dotted trail, the walk line of the maps and
-- the minimap, the stripe of the list's row) asks the same question and never keeps a verdict of its own.
--
-- The arrow is on one of these (the order Nav takes them, Nav.apply):
--   "hold"    a point held over everything: the way back to a corpse (Nav.Hold)
--   "point"   a point set by hand, a card or a button, or a trip (Nav.SetTarget, Nav.StartTrip)
--   "took"    an On the way line the arrow took by itself (Engine.ArrowLine)
--   "picked"  an On the way row the player clicked (Engine.ArrowLine)
--   "guide"   the guide's own goal, or a click on it
--   "none"    no target: dismissed, paused or nothing to lead to
-- Only a line, taken or picked, is "line"; every other owner is "normal". The rule reads live state each time (a few
-- comparisons, nothing kept), so it is never out of date; the event only tells the surfaces that paint once to paint
-- again. A line the arrow lets go stops being pink at once: the strip's two seconds (Core/Detour.lua) are words, not colour.
--
--   Course.Owner() -> owner, row         what the arrow is on; `row` is the list's row for "took" and "picked", when it shows
--   Course.Colour() -> "line" | "normal"  the class every surface wears
--   Course.CueOn() -> bool               the switches that carry the cue (fork.onTheWayToast or fork.onTheWayList) are on
--   event COURSE_COLOUR_CHANGED (class)  the class changed; a surface that paints once paints again
--
-- The colours of the map and the window (the user's rule, 2026-12-03). The route colour (the arrow's) is the main route, the
-- guide's goal: its map areas, its dotted line. The On the way colour always means On the way work, "while you are here,
-- knock these out as you go": the On the way map areas, their marks, the On the way block and its row stripe, whether or
-- not the arrow is on the line. It is pink in nearly every theme, cyan against a route colour near pink (Theme.DetourFor,
-- one rule that makes the `detour` token). The dotted line is the one surface that follows the arrow: the On the way
-- colour only while the arrow is on an On the way line (taken by itself, or picked by a click), else the route colour. One
-- question for every surface, Course.Look, and each surface says what it drew (Course.Painted) so the routing report can
-- say what colour each got and why.
--
--   Course.Look(role) -> token, why      the Theme token a surface wears, and the reason in words
--       role "way"    an On the way surface (area, mark, block, stripe): the On the way colour (detour) with the cues on
--       role "route"  a surface of the main route (a goal's area): the arrow's colour
--       role "trail"  the dotted line: the On the way colour while Course.Colour is "line", else the arrow's colour
--   Course.Paint(surface, list)          a surface says what it drew: list = { { subject, token, why }, ... }
--   Course.Painted() -> { { surface, at, list }, ... }   what the surfaces drew last, newest first
--   Course.ClearPainted()                forget it (Clear routing report)

local ADDON, ns = ...
local Course = ns.Course

Course.LINE, Course.NORMAL = "line", "normal"
Course.COLOUR_SECS = 1 -- while a line holds the arrow, look this often in case an event was missed

function Course.CueOn()
	local F = ns.Fork
	return F ~= nil and (F.On("onTheWayToast") or F.On("onTheWayList"))
end

function Course.Owner()
	local N, E = ns.Nav, ns.Engine
	if not (N and N.GetTarget and N.GetTarget() ~= nil) then return "none" end
	if N.IsHeld and N.IsHeld() then return "hold" end
	if (N.Trip and N.Trip()) or (N.IsOverride and N.IsOverride()) then return "point" end
	local how, line
	if E and E.ArrowLine then how, line = E.ArrowLine() end
	if how then return how, line end
	return "guide"
end

function Course.Colour()
	-- The arrow is asked many times a second: with no line aimed at (the guide's own goal, the commonest case) nothing
	-- else is read.
	local E = ns.Engine
	if not (E and E.ArrowLine and E.ArrowLine()) or not Course.CueOn() then return Course.NORMAL end
	local owner = Course.Owner()
	return (owner == "took" or owner == "picked") and Course.LINE or Course.NORMAL
end

-- The colour rule of the map and the window (see the head of this file).
Course.WAY, Course.ROUTE, Course.TRAIL = "way", "route", "trail"

local OWNERS = {
	hold = "a corpse run", point = "a point set by hand or a trip", took = "an On the way line it took",
	picked = "an On the way line the player picked", guide = "the guide's goal", none = "nothing",
}

function Course.Look(role)
	if role == Course.WAY then
		if Course.CueOn() then return "detour", "On the way work is always pink" end
		return "accent", "the On the way cues are off: the older accent"
	elseif role == Course.TRAIL then
		local owner = Course.Owner()
		if Course.Colour() == Course.LINE then return "detour", "the arrow is on " .. OWNERS[owner] end
		return "arrow", "the arrow is on " .. (OWNERS[owner] or owner) .. ", not an On the way line"
	end
	return "arrow", "the main route: the guide's goal"
end

-- What the surfaces drew: one list for each surface, replaced whole each time the surface paints.
local painted = {}

function Course.Paint(surface, list)
	local e = painted[surface]
	if not e then
		e = {}
		painted[surface] = e
	end
	e.surface, e.at, e.list = surface, GetTime(), list
end

function Course.Painted()
	local out = {}
	for _, e in pairs(painted) do
		if e.list and #e.list > 0 then out[#out + 1] = e end
	end
	table.sort(out, function(a, b) return a.surface < b.surface end)
	return out
end

function Course.ClearPainted()
	for k in pairs(painted) do painted[k] = nil end
end

-- Tell the surfaces that paint once. Events come in bunches (a line taken fires several): one look, a moment later,
-- when the state has settled.
local last, pending, ticker = Course.NORMAL, false, nil

local function look()
	pending = false
	local class = Course.Colour()
	if class ~= last then
		last = class
		ns.Fire("COURSE_COLOUR_CHANGED", class)
	end
	-- A line holds the arrow: check again now and then, so a hold, a death or a flight that no event told of cannot
	-- leave the dotted lines pink. Nothing runs while the arrow is on the guide.
	if class == Course.LINE and not ticker and ns.NewTicker then
		ticker = ns.NewTicker(Course.COLOUR_SECS, look)
	elseif class ~= Course.LINE and ticker then
		ticker:Cancel()
		ticker = nil
	end
end

function Course.LookColour()
	if pending then return end
	pending = true
	ns.After(0.05, look)
end

for _, event in ipairs({
	"ON_THE_WAY_TOOK", "ON_THE_WAY_DONE", "WHILE_HERE_CHANGED", "WAYPOINT_CHANGED", "STEP_CHANGED", "GUIDE_CHANGED",
	"HOPHOPQUEST_PAUSED",
}) do
	ns.On(event, Course.LookColour)
end
ns.On("SETTING_CHANGED", function(path)
	if path == "" or path == "fork" or path == "fork.onTheWayToast" or path == "fork.onTheWayList" then Course.LookColour() end
end)
