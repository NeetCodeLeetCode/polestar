-- The routing report's quest timeline (Core/QuestTimeline.lua): every accept, hand-in, abandon and objective change with
-- its clock time and age, oldest first, so a reader sees the order of play. A summary line comes first.
--
--   Quest timeline: 31 lines · 6 accepted (2 by hand) · 14 progress · 3 ready · 5 hand-ins · 1 left the log
--   Quest timeline, oldest first (the last 40 of 31 shown):
--     23:12:05 (9:53 ago) · accepted · quest 5386 accepted by hand, or started by an item or the game · off the guide
--
-- Ids and the objective text the game wrote, never a name.

local ADDON, ns = ...
local UI = ns.UI
local RR = UI.RoutingReport
local F = UI.ReportFormat

local SEP = " \194\183 "
local SHOWN = 40 -- lines listed

local function clock(e)
	return e.wall and date and date("%H:%M:%S", e.wall) or nil
end

-- One entry without its time: "accepted · quest 5386 ...". The session log writes the entry's text alone.
function RR.QuestEntryText(e)
	return e.kind .. SEP .. e.text
end

RR.AddSection("quests", function(add)
	local QT = ns.QuestTimeline
	if not QT then return end
	local list, c = QT.Entries(), QT.Counts()
	if #list == 0 then
		add("Quest timeline: nothing since the game loaded or the last clear")
		return
	end
	add(("Quest timeline: %d line%s%s%d accepted (%d by hand)%s%d progress%s%d ready%s%d hand-in%s%s%d left the log"):format(
		#list, #list == 1 and "" or "s", SEP, c.accepted, c.byHand, SEP, c.progress, SEP, c.ready, SEP, c.turnin, c.turnin == 1 and "" or "s", SEP, c.left))
	local from = math.max(1, #list - SHOWN + 1)
	add(("Quest timeline, oldest first (%s):"):format(from == 1 and "all kept" or ("the last %d of %d kept"):format(SHOWN, #list)))
	for i = from, #list do
		local e = list[i]
		local c_ = clock(e)
		add("  " .. (c_ and (c_ .. " (" .. F.ago(e.at) .. ")") or F.ago(e.at)) .. SEP .. RR.QuestEntryText(e))
	end
end, "top")

RR.AddClearer("quest timeline", function()
	if ns.QuestTimeline then ns.QuestTimeline.Clear() end
end)
