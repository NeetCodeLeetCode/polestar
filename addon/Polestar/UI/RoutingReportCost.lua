-- The routing report's "Planner cost" section: what each routing job cost since the game loaded (Core/Course/Stats.lua).
-- One line per job: how often it ran, the milliseconds each run took on average, the longest run, how many runs went over
-- the slow mark. A job of plain counts (an answer kept from the last solve) shows its count only. Read only.
--
--   Planner cost (ms; a slow run is over 4 ms):
--     reorder poll: 1402 runs, 0.02 ms each, longest 1.40 ms (3:12 ago), 0 slow
--     live answer kept from the last solve: 311 times

local ADDON, ns = ...
local UI = ns.UI
local RR = UI.RoutingReport
local F = UI.ReportFormat

RR.AddSection("cost", function(add)
	local Stats = ns.Course and ns.Course.Stats
	if not Stats then return end
	local rows = Stats.Rows()
	if #rows == 0 then
		add("Planner cost: nothing measured yet")
		return
	end
	add(("Planner cost (ms; a slow run is over %s ms):"):format(F.fixed(Stats.SLOW, 0)))
	for _, r in ipairs(rows) do
		if r.timed then
			-- When the longest run came tells a hitch at login (a cold read) from one in play.
			local when = r.maxAt and r.max > 0 and (" (" .. F.ago(r.maxAt) .. ")") or ""
			add(("  %s: %d run%s, %s ms each, longest %s ms%s, %d slow"):format(r.name, r.n, r.n == 1 and "" or "s", F.fixed(r.total / math.max(r.n, 1), 2), F.fixed(r.max, 2), when, r.slow))
		else
			add(("  %s: %d time%s"):format(r.name, r.n, r.n == 1 and "" or "s"))
		end
	end
end, "after")

RR.AddClearer("planner cost", function()
	if ns.Course and ns.Course.Stats then ns.Course.Stats.Clear() end
end)
