-- What the player does with a row of the On the way list (fork, rides on switch fork.onTheWayList): one word per row,
-- read from the answer the planner already gave. No new numbers: the arrow's own take (the held row) and the line's
-- place on the way (Own.hereWay: e.way, e.waySecs) decide.
--
--   WayVerdict.Of(v) -> key, secs, back
--       key   "now"    the arrow leads to this row (taken by itself or clicked): stop and do it
--             "pass"   the work is near the path but the planner does not stop for it: do it if you walk past, keep going
--                      (also a wide objective, worked as the player meets it)
--             "later"  the work fits on a later leg of the route, before one of the guide's next stops or after the last: not yet
--             "off"    off the route (shown dimmed, Autopilot off): no word
--             nil      the planner gave the row no answer (a vendor, a flight path, a line of the step on screen,
--                      one not weighed yet): the row says nothing rather than guess
--       secs  the extra seconds the planner counted (walk and work), or nil
--       back  the guide step that asks for the same work later, or nil (done on the way, that step is shorter or skipped)
--
-- Both layouts, the row's tooltip, the arrow's note, the routing report and the scenario kit read this one rule.

local ADDON, ns = ...
local WayVerdict = {}
ns.WayVerdict = WayVerdict

-- The rule on its scalars, so a view (WayVerdict.Of) and a line of the poll (Engine.PassCount) read one answer.
function WayVerdict.Key(lead, off, way, wide)
	if lead then return "now" end
	if off or way == "off" then return "off" end
	if way == "later" then return "later" end
	if way == "now" or wide then return "pass" end
	return nil
end

function WayVerdict.Of(v)
	if type(v) ~= "table" then return nil end
	local key = WayVerdict.Key(v.wayLead, v.wayOff, v.way, v.wayWide)
	if not key then return nil end
	local secs = v.waySecs and math.floor(v.waySecs + 0.5) or nil
	local back = v.later and v.firstStep or nil
	return key, secs, back
end

-- The note under the arrow (Nav/Arrow.lua), the same words as the row in two states only:
--   "now"   the arrow leads to an On the way line it took, or one the player picked: stop and clear it
--   "pass"  the arrow leads to the guide's own goal while the list holds work the planner does not stop for: keep walking,
--           do it only if you pass it
-- Any other state (a corpse run, a trip, a point set by hand, the guide's goal with no such work) has no note. Rides on
-- the switch fork.onTheWayList. -> key, text | nil
function WayVerdict.ArrowNote()
	local F, C, E = ns.Fork, ns.Course, ns.Engine
	if not (F and F.On("onTheWayList") and C and C.Owner) then return nil end
	local owner = C.Owner()
	local key
	if owner == "took" or owner == "picked" then
		key = "now"
	elseif owner == "guide" and E and E.PassCount and E.PassCount() > 0 then
		key = "pass"
	end
	if not key then return nil end
	return key, key == "now" and ns.L["Clear it now"] or ns.L["Only if passing"]
end
