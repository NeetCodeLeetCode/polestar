-- The routing report's "On the way" section (fork): the work the route brings back on the way, and the XP the
-- quest of the line the arrow holds opens (Core/ChainValue.lua). Read only; quest ids and numbers, never titles.
--
--   On the way: 6 While you're here candidates, 1 from steps the route passed (quests 888) · passed quests on the
--     way on · flight step shown on
--   Held line: quest 844 opens 6620 XP over 7 quests at level 20
--   Last line taken: quest 888 (passed), about 350 XP for 64 s · toast shown · let go 12 s ago: you skipped the line
--   Route cues: showing quest 888, 64 s extra · strip on screen · arrow color detour · strip held 2 s · arrow
--     color from 3 s of extra walking · toast over 10 s and 2% of a level   (or "none showing" in place of the
--     first part)

local ADDON, ns = ...
local UI = ns.UI
local RR = UI.RoutingReport
local F = UI.ReportFormat
local ipairs, tostring, type = ipairs, tostring, type

local SEP = " \194\183 "

local function onOff(id) return ns.Fork and ns.Fork.On(id) and "on" or "off" end

local function candidateLine(add)
	local E = ns.Engine
	local list = E and E.GetWhileHereCandidates and E.GetWhileHereCandidates()
	if type(list) ~= "table" then return end
	local passed, quests = 0, {}
	for _, c in ipairs(list) do
		if c.passed then
			passed = passed + 1
			if c.quest then quests[#quests + 1] = tostring(c.quest) end
		end
	end
	local line = ("On the way: %d While you're here candidates, %d from steps the route passed"):format(#list, passed)
	if #quests > 0 then line = line .. " (quests " .. table.concat(quests, ", ") .. ")" end
	add(line .. SEP .. "passed quests on the way " .. onOff("passedWork") .. SEP .. "flight step shown " .. onOff("travelShown"))
end

local function heldLine(add)
	local E, CV, C = ns.Engine, ns.ChainValue, ns.Compat
	local state = E and E.RoutingState and E.RoutingState()
	local q = state and state.aim and state.aim.held and state.aim.held.quest
	local g = E and E.GetGuide and E.GetGuide()
	local info = C and C.GetPlayerInfo and C.GetPlayerInfo()
	local level = info and info.level
	if not (q and g and level and CV and CV.Of) then return end
	local xp, quests = CV.Of(q, level, g)
	add(("Held line: quest %s opens %d XP over %d quests at level %d"):format(tostring(q), xp, quests, level))
end

-- The last line the arrow took (Core/OnTheWay.lua's record), whether the toast told it, and how it ended.
local function lastLine(add)
	local OTW = ns.OnTheWay
	local d = OTW and OTW.Last and OTW.Last()
	if not d then return end
	local parts = { ("Last line taken: quest %s (%s)"):format(tostring(d.quest), tostring(d.source)) }
	local secs = math.floor((d.secs or 0) + 0.5)
	parts[1] = parts[1] .. (d.xp and (", about %d XP for %d s"):format(d.xp, secs) or (", %d s"):format(secs))
	parts[#parts + 1] = d.told and "toast shown" or (d.quiet and ("no toast: " .. d.quiet) or "no toast")
	if d.let then parts[#parts + 1] = "let go " .. F.ago(d.let) .. (d.why and (": " .. tostring(d.why)) or "") end
	add(table.concat(parts, SEP))
end

-- What the player sees of the modified route now (Core/Detour.lua): the strip in the guide window and the colour the
-- arrow wears (Core/Course/Colour.lua: what it is on, and the class), with the gates that decide them (the strip's and
-- the toast's).
local function cuesLine(add)
	local D, OTW, RS = ns.Detour, ns.OnTheWay, UI.RouteStrip
	if not (D and OTW and RS) then return end
	local d = D.Line()
	local now = "none showing"
	if d then
		now = ("showing quest %s, %d s extra%sstrip %s"):format(
			tostring(d.quest), math.floor((d.secs or 0) + 0.5), SEP, RS.Wants() and "on screen" or "window closed")
	end
	local C = ns.Course
	local owner, class = "?", "?"
	if C and C.Owner then owner, class = C.Owner(), C.Colour() end
	add(("Route cues: %s%sarrow on %s, color %s%sstrip held %d s%stoast over %d s and %d%% of a level"):format(
		now, SEP, owner, class == "line" and "line pink" or "normal", SEP, D.HOLD, SEP, OTW.QUIET_SECS, OTW.MIN_PCT))
end

RR.AddSection("on the way", function(add)
	candidateLine(add)
	heldLine(add)
	lastLine(add)
	cuesLine(add)
end, "after")

-- Clear routing report forgets the last line taken, never what the toast has told (its pacing).
RR.AddClearer("on the way", function()
	local OTW = ns.OnTheWay
	if OTW and OTW.ClearLast then OTW.ClearLast() end
end)
