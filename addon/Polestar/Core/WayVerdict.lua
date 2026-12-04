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
-- Both layouts, the row's tooltip, the routing report and the scenario kit read this one function.

local ADDON, ns = ...
local WayVerdict = {}
ns.WayVerdict = WayVerdict

function WayVerdict.Of(v)
	if type(v) ~= "table" then return nil end
	local key
	if v.wayLead then
		key = "now"
	elseif v.wayOff or v.way == "off" then
		key = "off"
	elseif v.way == "later" then
		key = "later"
	elseif v.way == "now" or v.wayWide then
		key = "pass"
	end
	if not key then return nil end
	local secs = v.waySecs and math.floor(v.waySecs + 0.5) or nil
	local back = v.later and v.firstStep or nil
	return key, secs, back
end
