-- The routing report's "Autopilot ignores" line (fork): the quests in the log that no guide of the route plans, whose work
-- Autopilot leaves alone (Core/OffGuide.lua). Ids only, never a title. The line is there with Autopilot on and says "none"
-- when nothing is ignored, so a report shows the rule was on.
--
--   Autopilot ignores: 5386, 1481 · no guide of the route takes them (quests you took by hand)

local ADDON, ns = ...
local UI = ns.UI
local RR = UI.RoutingReport
local table = table

RR.AddSection("Autopilot ignores", function(add)
	local OG = ns.OffGuide
	if not (OG and OG.On()) then return end
	if OG.Included() then
		add("Autopilot ignores: none · you chose to include quests you picked up by hand (behavior.handPicked)")
		return
	end
	local list = OG.List()
	if #list == 0 then
		add("Autopilot ignores: none")
		return
	end
	add(("Autopilot ignores: %s · no guide of the route takes them (quests you took by hand)"):format(table.concat(list, ", ")))
end, "after")
