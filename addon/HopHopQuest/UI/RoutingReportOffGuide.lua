-- The routing report's "Autopilot ignores" and "Auction house buys" lines (fork): the quests in the log that no guide of the route plans, whose work
-- Autopilot leaves alone (Core/OffGuide.lua). Ids only, never a title. The line is there with Autopilot on and says "none"
-- when nothing is ignored, or "not applied" with the reason, so a report shows whether the rule ran.
--
--   Autopilot ignores: 5386, 1481 · no guide of the route takes them (quests you took by hand)

local ADDON, ns = ...
local UI = ns.UI
local RR = UI.RoutingReport
local table = table

RR.AddSection("Autopilot ignores", function(add)
	local OG = ns.OffGuide
	if not (OG and ns.Hands and ns.Hands.On()) then return end
	-- The line is there with Autopilot on, so a report always says whether the rule ran.
	if not OG.On() then
		add("Autopilot ignores: not applied · no level-range guide is open and no guide for your level to judge the route by")
		return
	end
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

-- The auction house buys the reminder and the list offer (Quests/AuctionBuys.lua), and the log quests it leaves out because
-- the route went past their hand-in or Autopilot ignores them. Ids only.
--
--   Auction house buys: item 4306 for quests 9033, 9034 · left out (the route does not come back): quests 1203
RR.AddSection("Auction house buys", function(add)
	local AB = ns.AuctionBuys
	if not (AB and AB.On()) then return end
	local parts = {}
	for _, e in ipairs(AB.List("all")) do
		local qs = {}
		for i, q in ipairs(e.quests) do qs[i] = q.id end
		parts[#parts + 1] = ("item %d for quests %s"):format(e.item, table.concat(qs, ", "))
	end
	local left = AB.LeftOut()
	local line = "Auction house buys: " .. (#parts > 0 and table.concat(parts, "; ") or "none")
	if #left > 0 then line = line .. " · left out (the route does not come back): quests " .. table.concat(left, ", ") end
	if #parts > 0 or #left > 0 then add(line) end
end, "after")
