-- The routing report's block for other addons (Core/AddonLog.lua): which addons HopHopQuest looked for, the latest state of
-- each integration, and the lines in the order they came, so a reader sees a clash or a failed call without asking the
-- player. A problem line comes first. The session log writes the same lines (kind "addon").
--
--   Other addons: 9 lines · 3 addons met · 1 problem
--     Looked for: TomTom installed, Spoken_Quests not installed or turned off, ...
--     Latest state of each:
--       Questie · tracker captions · problem · call failed: ...
--       TomTom · waypoint · mirrors the target
--     Lines, oldest first (the last 40 of 55 kept):
--       23:12:05 (9:53 ago) · TomTom · waypoint · mirrors the target
--
-- Folder names and the addon's own words, never a character name.

local ADDON, ns = ...
local UI = ns.UI
local RR = UI.RoutingReport
local F = UI.ReportFormat

local SEP = " \194\183 "
local SHOWN = 40 -- lines listed

local function clock(e)
	return e.wall and date and date("%H:%M:%S", e.wall) or nil
end

-- One line without its time: "TomTom · waypoint · mirrors the target". The session log writes it alone.
function RR.AddonEntryText(e)
	if e.problem then return table.concat({ e.addon, e.topic, "PROBLEM", e.text }, SEP) end
	return table.concat({ e.addon, e.topic, e.text }, SEP)
end

RR.AddSection("addons", function(add)
	local AL = ns.AddonLog
	if not AL then return end
	local list, s = AL.Entries(), AL.Summary()
	if #list == 0 then
		add("Other addons: nothing noted since the game loaded or the last clear")
		return
	end
	add(("Other addons: %d line%s%s%d addon%s met%s%d problem%s"):format(#list, #list == 1 and "" or "s", SEP, s.addons,
		s.addons == 1 and "" or "s", SEP, s.problems, s.problems == 1 and "" or "s"))
	local looked, states = {}, AL.States()
	for _, st in ipairs(states) do
		if st.topic == "installed" then looked[#looked + 1] = ("%s %s"):format(st.addon, st.text) end
	end
	if #looked > 0 then add("  Looked for: " .. table.concat(looked, ", ")) end
	add("  Latest state of each:")
	for _, st in ipairs(states) do
		if st.topic ~= "installed" then
			add("    " .. RR.AddonEntryText(st) .. (st.repeats > 1 and (" (seen " .. st.repeats .. " times)") or ""))
		end
	end
	local from = math.max(1, #list - SHOWN + 1)
	add(("  Lines, oldest first (%s):"):format(from == 1 and "all kept" or ("the last %d of %d kept"):format(SHOWN, #list)))
	for i = from, #list do
		local e = list[i]
		local c = clock(e)
		add("    " .. (c and (c .. " (" .. F.ago(e.at) .. ")") or F.ago(e.at)) .. SEP .. RR.AddonEntryText(e))
	end
end, "top")

RR.AddClearer("other addons", function()
	if ns.AddonLog then ns.AddonLog.Clear() end
end)
