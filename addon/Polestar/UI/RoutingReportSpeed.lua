-- The routing report's "Land speed" line (fork, switch fork.landSpeed): the run speed the client gives now, the
-- speed the player keeps on land (Nav/LandSpeed.lua: the median of its readings) and the speeds the travel planner
-- counts for its walks. Read only. Clear routing report keeps the readings: they are a state, not a history.
--
--   Land speed: on · run speed now 9.1 yd/s · kept on land 9.1 yd/s (42 readings) · the planner counts 9.1 yd/s
--     on measured walks and 9.1 yd/s on straight lines (plain run 7.0 yd/s, straight lines at most 9.8 yd/s)
--   Land speed: on · run speed now 7.0 yd/s · 5 of 15 readings so far · the planner counts a plain run, 7.0 yd/s
--   Land speed: off · the planner counts a plain run, 7.0 yd/s

local ADDON, ns = ...
local RR = ns.UI.RoutingReport
local type, table = type, table

local SEP = " \194\183 "

local function yds(v)
	return type(v) == "number" and ("%.1f yd/s"):format(v) or "?"
end

RR.AddSection("landSpeed", function(add)
	local LS = ns.Nav and ns.Nav.LandSpeed
	if not LS then return end
	local s = LS.State()
	local plain = "the planner counts a plain run, " .. yds(LS.RUN)
	if not s.on then return add("Land speed: off" .. SEP .. plain) end
	local parts = { "Land speed: on", "run speed now " .. yds(s.run) }
	if not s.land then
		parts[#parts + 1] = ("%d of %d readings so far"):format(s.samples, s.need)
		parts[#parts + 1] = plain
	else
		parts[#parts + 1] = ("kept on land %s (%d readings, %d faster than a plain run)"):format(yds(s.land), s.samples, s.faster or 0)
		-- The speed of the latest readings, held STREAK in a row, is the speed kept; before that, the median of all of them.
		parts[#parts + 1] = ("the latest %s held %d reading%s in a row%s"):format(yds(s.streakSpeed), s.streak or 0, s.streak == 1 and "" or "s",
			(s.streak or 0) >= LS.STREAK and ", so it counts at once" or (", the median counts until it holds " .. LS.STREAK))
		if s.walk > LS.RUN then
			parts[#parts + 1] = ("the planner counts %s on measured walks and %s on straight lines (plain run %s, straight lines at most %s)")
				:format(yds(s.walk), yds(s.straight), yds(LS.RUN), yds(LS.RUN * LS.STRAIGHT_MAX))
		else
			parts[#parts + 1] = plain
		end
	end
	add(table.concat(parts, SEP))
end, "after")
