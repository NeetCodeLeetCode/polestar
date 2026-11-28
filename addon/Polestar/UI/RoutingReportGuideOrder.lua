-- The routing report's guide order section (Core/GuideOrder.lua): whether the improved guide order is on, and which
-- guides it moved runs in this session, with the seconds of walking each run saves on the model's numbers. Guide ids
-- and numbers only, never quest titles.

local ADDON, ns = ...
local UI = ns.UI
local RR = UI.RoutingReport

local MAX_ROWS = 6

RR.AddSection("guide order", function(add)
	local G = ns.GuideOrder
	if not G then return end
	local moved = G.Moved()
	add(("Improved guide order: %s%s"):format(ns.Fork.On("guideOrder") and "on" or "off",
		#moved > 0 and (", " .. #moved .. " guide(s) moved this session") or ", no guide moved this session"))
	for i = 1, math.min(#moved, MAX_ROWS) do
		local m = moved[i]
		add(("Guide order: %s, %d run(s), about %d s of walking saved"):format(m.id, m.runs, m.seconds))
	end
end, "after")
