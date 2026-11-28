-- The routing report's "On the way" section (fork): the work the route brings back on the way, and the XP the
-- quest of the line the arrow holds opens (Core/ChainValue.lua). Read only; quest ids and numbers, never titles.
--
--   On the way: 6 While you're here candidates, 1 from steps the route passed (quests 888) · passed quests on the
--     way on · flight step shown on
--   Held line: quest 844 opens 6620 XP over 7 quests at level 20

local ADDON, ns = ...
local UI = ns.UI
local RR = UI.RoutingReport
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

RR.AddSection("on the way", function(add)
	candidateLine(add)
	heldLine(add)
end, "after")
