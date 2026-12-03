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

-- The arrow's colour as the surfaces last heard it (the report and the tests).
function Course.ColourHeard() return last end

for _, event in ipairs({
	"ON_THE_WAY_TOOK", "ON_THE_WAY_DONE", "WHILE_HERE_CHANGED", "WAYPOINT_CHANGED", "STEP_CHANGED", "GUIDE_CHANGED",
	"POLESTAR_PAUSED",
}) do
	ns.On(event, Course.LookColour)
end
ns.On("SETTING_CHANGED", function(path)
	if path == "" or path == "fork" or path == "fork.onTheWayToast" or path == "fork.onTheWayList" then Course.LookColour() end
end)
