-- The routing report's change logs: the last guide changes and step changes, each with WHO caused it (you: a click, a
-- command or a key; or the addon on its own) and where in the addon it came from (Core/GuideLog.lua). The arrow's own log
-- (UI/RoutingReportArrow.lua) says the same for each arrow change. Read only; ids and file names, never a name.
--
--   Who moved things: guide changes: 3 by you (a click), 2 by the addon on its own · step changes: 1 by you (a click), 7 by the addon on its own
--   Guide changes, oldest first (the last 40 kept):
--     23:12:05 (9:53 ago) · lookup/pickup/ruins-of-lordaeron to forever/horde/..., you (a click) · via UI/GuideFrameTabs.lua:46 < Core/Engine.lua:11940 SelectTab
--   Step changes, oldest first (the last 40 kept):
--     23:14:44 (7:00 ago) · forever/horde/...: step 7 to step 134 · the addon on its own · via Core/Engine.lua:11621

local ADDON, ns = ...
local UI = ns.UI
local RR = UI.RoutingReport
local F = UI.ReportFormat

local SEP = " \194\183 "

local function clock(e)
	return e.wall and date and date("%H:%M:%S", e.wall) or nil
end

local function when(e)
	local c = clock(e)
	return c and (c .. " (" .. F.ago(e.at) .. ")") or F.ago(e.at)
end

-- "3 by you (a click), 2 by the addon on its own"
local function tally(entries)
	local n = { click = 0, command = 0, auto = 0 }
	for _, e in ipairs(entries) do n[e.who or "auto"] = (n[e.who or "auto"] or 0) + (e.n or 1) end
	local GL = ns.GuideLog
	local parts = {}
	for _, who in ipairs({ "click", "command", "auto" }) do
		if n[who] > 0 then parts[#parts + 1] = ("%d by %s"):format(n[who], GL.WhoText(who)) end
	end
	return #parts > 0 and table.concat(parts, ", ") or "none"
end

-- The log keeps the guide's own step index (what the arrow log calls "guide step"), not the number on screen, which
-- skips the steps hidden from this character: both read "step N" before and named two different steps.
local function stepText(step) return ns.GuideLog.StepName(step) end
local function guideText(id) return ns.GuideLog.GuideName(id) end

-- What follows the name of the change: who made it, why, and how often it came again.
local function tail(parts, e)
	parts[#parts + 1] = F.by(e.who, e.via)
	if e.why then parts[#parts + 1] = "because " .. e.why end
	if (e.n or 1) > 1 then parts[#parts + 1] = ("%d times, last %s"):format(e.n, F.ago(e.at)) end
	return table.concat(parts, SEP)
end

-- One guide change or step change without its time. The change blocks and the session log (HopHopQuest_SessionLog)
-- write an entry with these.
function RR.GuideChangeText(e)
	return tail({ ("from %s to %s"):format(guideText(e.from), guideText(e.to)) }, e)
end

function RR.StepChangeText(e)
	return tail({ ("%s: %s to %s"):format(guideText(e.guide), stepText(e.from), stepText(e.to)) }, e)
end

RR.AddSection("changes", function(add)
	local GL = ns.GuideLog
	if not GL then return end
	local guides, steps = GL.Entries(), GL.StepEntries()
	add(("Who moved things: guide changes: %s%sstep changes: %s"):format(tally(guides), SEP, tally(steps)))
	if #guides == 0 then
		add("Guide changes: none since the game loaded")
	else
		add(("Guide changes, oldest first (the last %d kept):"):format(GL.MAX))
		for _, e in ipairs(guides) do add("  " .. when(e) .. SEP .. RR.GuideChangeText(e)) end
	end
	if #steps == 0 then
		add("Step changes: none since the game loaded")
	else
		add(("Step changes, oldest first (the last %d kept):"):format(GL.MAX))
		for _, e in ipairs(steps) do add("  " .. when(e) .. SEP .. RR.StepChangeText(e)) end
	end
end, "before")

RR.AddClearer("guide and step changes", function()
	if ns.GuideLog then ns.GuideLog.Clear() end
end)
