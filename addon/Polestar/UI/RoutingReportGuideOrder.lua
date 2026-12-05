-- The routing report's guide order section (Core/GuideOrder.lua): whether the Polestar Plus guide (the improved guide order) is on, and which
-- guides it moved runs in when they were read in (not what the player walked), and for the guide in use the seconds of
-- walking the runs save on the model's numbers. Guide ids and numbers only, never quest titles.

local ADDON, ns = ...
local UI = ns.UI
local RR = UI.RoutingReport

local MAX_ROWS = 6

RR.AddSection("guide order", function(add)
	local G = ns.GuideOrder
	if not G then return end
	local moved = G.Moved()
	add(ns.Brand.Text("Polestar Plus guide: %s%s"):format(ns.Fork.On("guideOrder") and "on" or "off",
		#moved > 0 and (", applied to " .. #moved .. " guide(s) when the guides were read in") or ", applied to no guide when the guides were read in"))
	-- The saving is the tool's walking model, not a measure of play, and it belongs to the guide in use only.
	local E = ns.Engine
	local g = E and E.GetGuide and E.GetGuide()
	local current = g and g.id
	local listed = 0
	for _, m in ipairs(moved) do
		if m.id == current then
			add(("Guide order, this guide: %d run(s) moved, about %d s of walking saved on the model's numbers"):format(m.runs, m.seconds))
		elseif listed < MAX_ROWS then
			listed = listed + 1
			add(("Guide order, applied at load: %s, %d run(s) moved"):format(m.id, m.runs))
		end
	end
	if current and ns.GuideOrderData and ns.GuideOrderData[current] and ns.Fork.On("guideOrder") then
		local here = false
		for _, m in ipairs(moved) do if m.id == current then here = true end end
		if not here then add("Guide order, this guide: it has runs, none moved (the race was not checked for them or the guide changed)") end
	end
end, "after")
