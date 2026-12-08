-- The routing report's "Shared work" lines (fork): the open objectives of the quest log that share a creature with the goal
-- the arrow leads to, and where each one's line stands (Engine.SharedWork): shown, taken, resting, or why none was built.
-- One row for each open objective, so a quest the planner never weighed says why (the report of 2026-12-03: the Savannah
-- Lion Tusks that the prowlers under the player's sword drop had no line, and the report said nothing). Read only; the
-- words are the goal's and the objectives' (creature and item names), numbers and rules, never a quest title.
--
--   Shared work: the arrow's goal is Kill Savannah Prowler · its creatures: Savannah Prowler
--     quest 821 objective 1 · Savannah Lion Tusk, 2 left · shares Savannah Prowler with the goal · shown, on the way now, +4 s
--     quest 821 objective 2 · Plainstrider Kidney, 5 left · shares no creature with the goal · no line: its nearest place is 410 yd away, over the radius of 180 yd

local ADDON, ns = ...
local UI = ns.UI
local RR = UI.RoutingReport
local tostring, table, ipairs = tostring, table, ipairs

RR.AddSection("Shared work", function(add)
	local E = ns.Engine
	local sw = E and E.SharedWork and E.SharedWork()
	if not (sw and #sw.rows > 0) then return end
	add(("Shared work: the arrow's goal is %s%s"):format(sw.goal and sw.goal ~= "" and sw.goal or "none",
		#sw.mobs > 0 and (" · its creatures: " .. table.concat(sw.mobs, ", ")) or ""))
	for _, r in ipairs(sw.rows) do
		add(("  quest %s objective %d · %s, %d left · %s%s · %s"):format(tostring(r.quest), r.line, tostring(r.text or "?"), r.left,
			#r.shares > 0 and ("shares " .. table.concat(r.shares, ", ") .. " with the goal") or "shares no creature with the goal",
			r.free > 0 and (" · %d of its units are free beside the goal"):format(r.free) or "", r.why))
	end
end, "after")
