-- The routing report's player block (Core/PlayerLog.lua): what the player did by hand, each action with its verdict
-- against the guide's plan, and a summary on top of the report so a reader sees the player's own choices before any
-- addon behaviour. A line here is the player's action, never an addon fault; the addon's own moves are in the change logs.
--
--   Player actions vs plan: 9 in the last 24 · 2 on the plan · 4 look only · 2 your choice · 1 off the guide
--     View: 2 steps behind the live step (guide step 5, live step 7)
--     Churn: 4 Back or Next presses within 60 s
--   Last player actions, oldest first:
--     23:12:05 (9:53 ago) · accept · off the guide · quest 5386 entered the log ... Off the guide: no open guide takes this quest ...
--
-- Ids and file names only, never a name.

local ADDON, ns = ...
local UI = ns.UI
local RR = UI.RoutingReport
local F = UI.ReportFormat

local SEP = " \194\183 "
local SHOWN = 12 -- actions listed

local LABELS = { plan = "on the plan", view = "look only", choice = "your choice", off = "off the guide" }
local ORDER = { "plan", "view", "choice", "off" }

local function clock(e)
	return e.wall and date and date("%H:%M:%S", e.wall) or nil
end

-- One action without its time: "accept · off the guide · <verdict> · you (a click) via ...". The session log writes it too.
function RR.PlayerActionText(e)
	local parts = { e.kind, LABELS[e.class] or e.class, e.text }
	if e.who == "click" or e.who == "command" then parts[#parts + 1] = F.by(e.who, e.via) end
	return table.concat(parts, SEP)
end

RR.AddSection("player", function(add)
	local PL = ns.PlayerLog
	if not PL then return end
	local list, s = PL.Entries(), PL.Summary()
	if #list == 0 then
		add("Player actions vs plan: none since the game loaded or the last clear. A step or guide the addon moved on its own is not one.")
		return
	end
	local parts = { ("%d in the last %d"):format(s.n, PL.MAX) }
	for _, class in ipairs(ORDER) do
		if (s.byClass[class] or 0) > 0 then parts[#parts + 1] = ("%d %s"):format(s.byClass[class], LABELS[class]) end
	end
	add("Player actions vs plan: " .. table.concat(parts, SEP))
	add("  Each line below is the player's own action. None is an addon fault; the addon's own moves are under Who moved things.")
	if s.netSteps then
		local n = math.abs(s.netSteps)
		add(("  View: %d step%s %s the live step (guide step %d, live step %d)"):format(n, n == 1 and "" or "s",
			s.netSteps < 0 and "behind" or "ahead of", s.netSteps + (PL.Live()), PL.Live()))
	end
	if s.run >= PL.CHURN_MIN then
		add(("  Churn: %d Back or Next presses or step picks within %d s of each other"):format(s.run, PL.CHURN_SECS))
	end
	add(("Last player actions, oldest first (the last %d shown):"):format(math.min(#list, SHOWN)))
	for i = math.max(1, #list - SHOWN + 1), #list do
		local e = list[i]
		local c = clock(e)
		add("  " .. (c and (c .. " (" .. F.ago(e.at) .. ")") or F.ago(e.at)) .. SEP .. RR.PlayerActionText(e))
	end
end, "top")

RR.AddClearer("player actions", function()
	if ns.PlayerLog then ns.PlayerLog.Clear() end
end)
