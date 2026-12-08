-- The On the way list (fork, switch fork.onTheWayList): the guide window's While you're here panel, its row toast and
-- its map tooltips are named "On the way". The rows themselves come from Engine.GetWhileHereList (Own.wayList: walking
-- order, the line under each row, the rows off the route dimmed). This file holds only the words the maintainer's
-- panel, toast and map pins read, so their files change by one call each.
--
--   UI.WayLabel() -> text          "On the way" with the switch on, else "While you're here"
--   UI.WayTipLabel() -> text       the same with a colon, for a tooltip's head
--   UI.WayNames() -> bool          the open guide window's list names the line the arrow leads to (its first row): the
--                                  Route now strip and the On the way toast then leave that line to the row
--   UI.WayToken() -> token, why   the Theme token the On the way block wears (bar, rule, label, edge): the detour pink, always,
--                                  with the list on (Course.Look "way", Core/Course/Colour.lua); the accent with it off
--   UI.WayHeld(v) -> bool          the view is the row the arrow leads to, with Course.Colour saying the arrow is on a line
--   UI.WayHead(label, fold) -> text    the heading: the label, then "  ·  → GOAL" (the arrow is Theme.Arrow: "->" in a face without "→"), the goal the work is on the way to
--                                  (Engine.WayTo), in the main route's colour; the label alone with no goal. fold: a function
--                                  that sets the goal's name in the layout's case (Atlas's capitals) before it is cut
--   UI.WayHeading(label) -> text   UI.WayHead with the list on, else the label as it is (the Standard window's panel)
--   UI.WayMark(row, v)             the row the arrow leads to wears the detour colour's stripe, taken by itself or clicked
--                                  (UI.WayHeld; v nil: a row of another kind)
--   UI.WayVerdict(v) -> word, token, tip   what to do with a row (Core/WayVerdict.lua): "Now", "If passing" or "Later", the
--                                  Theme token it wears (the On the way colour for Now, muted for the others) and its
--                                  tooltip sentence; nil with the list off, or for a row the planner did not weigh
--   UI.WayLine(v) -> text          the row's line under it: the verdict's word in its colour, then the planner's seconds (and
--                                  the stop a later row leads on to). Both layouts read it (UI.HereStep) and the compact window
--                                  keeps it. Nil: the row keeps its own words (off the route, not weighed, the switch off)

local ADDON, ns = ...
local UI, L, W = ns.UI, ns.L, ns.Widgets

local STRIPE = 3
-- A long goal is cut at a word, with "…", to WAY_TO_MAX bytes; a cut that leaves under WAY_TO_MIN, or a word too long to cut,
-- names no goal (a cut goal reads worse than none).
local WAY_TO_MAX, WAY_TO_MIN = 22, 8

local function on() return ns.Fork ~= nil and ns.Fork.On("onTheWayList") end

function UI.WayLabel()
	return on() and L["On the way"] or L["While you're here"]
end

function UI.WayTipLabel()
	return on() and L["On the way:"] or L["While you're here:"]
end

function UI.WayToken()
	local C = ns.Course
	if on() and C and C.Look then return C.Look("way") end
	return "accent", "the On the way list is off"
end

function UI.WayNames()
	local E, G = ns.Engine, UI.GuideFrame
	if not (E and E.ListHoldsArrow and E.ListHoldsArrow()) then return false end
	return G ~= nil and G.frame ~= nil and G.frame:IsVisible() and true or false
end

-- Whether a row's view is the row the arrow leads to while the arrow is on an On the way line (the one rule the stripe and
-- the routing report both read).
function UI.WayHeld(v)
	local C = ns.Course
	return v ~= nil and v.wayLead == true and C ~= nil and C.Colour() == "line"
end

function UI.WayMark(row, v)
	local held = UI.WayHeld(v)
	if not row.psWayStripe then
		if not held then return end
		local t = W.Tex(row, "ARTWORK", nil, (UI.WayToken()))
		t:SetPoint("TOPLEFT", row, "TOPLEFT", 0, 0)
		t:SetPoint("BOTTOMLEFT", row, "BOTTOMLEFT", 0, 0)
		t:SetWidth(STRIPE)
		row.psWayStripe = t
	end
	row.psWayStripe:SetShown(held)
end

-- A goal's name cut to fit, or nil. `read`: the Engine function that names it.
local function goalName(read, fold)
	local E = ns.Engine
	local s = E and E[read] and E[read]()
	if type(s) ~= "string" or s == "" or s:find("[{|]") then return nil end
	if fold then s = fold(s) end
	if #s <= WAY_TO_MAX then return s end
	local cut = s:sub(1, WAY_TO_MAX):match("^(.*%S)%s")
	if not cut or #cut < WAY_TO_MIN then return nil end
	return cut .. "\226\128\166"
end

-- The goal the work is on the way to, cut to fit, or nil: Engine.WayTo is nil while the arrow leads to the panel's own row, a
-- trip, a point or a corpse (the heading then names no goal).
local function wayGoal(fold) return goalName("WayTo", fold) end

function UI.WayHead(label, fold)
	local to = wayGoal(fold)
	if not to then return label end
	local N = ns.Nav
	local r, g, b
	if N and N.RGB then r, g, b = N.RGB("arrow") end
	if not r then r, g, b = ns.Theme.Color("textDim") end
	-- The arrow of the face the text is drawn in (Theme.Arrow): the game font has no "→" and drew a box here.
	return ("%s  \194\183  |cff%02x%02x%02x%s %s|r"):format(label, math.floor(r * 255 + 0.5), math.floor(g * 255 + 0.5), math.floor(b * 255 + 0.5), ns.Theme.Arrow(), to)
end

function UI.WayHeading(label)
	return on() and UI.WayHead(label) or label
end

-- The verdict at the end of a Still to do row (fork.worthIt; the row's tooltip has the long form: minutes there and back, the
-- ratio and the bar): "worth it, 2.1x" or "not worth it", with the Theme token it wears (green marks a gain, so
-- the worth-it verdict is green and the other muted). nil for a row with no worth (the switch is off, or none was weighed).
-- Both layouts read this one rule: the Standard row ends in it, Atlas's row carries it on a line of its own.
-- A row that says "worth it" keeps the word until its ratio falls below HOLD times the bar, so the verdict does not flip
-- back and forth as the walk to the quest changes the ratio by a few hundredths (`quest`: the row's quest).
UI.VERDICT_HOLD = 0.9
local held = {} -- quest -> true: the row said "worth it"
function UI.StillVerdict(worth, quest)
	if not worth then return nil end
	local bar = ns.Bar.LEAVE
	local ok = worth >= bar or (quest ~= nil and held[quest] == true and worth >= bar * UI.VERDICT_HOLD)
	if quest ~= nil then held[quest] = ok or nil end
	if ok then return string.format(L["worth it, %.1fx"], worth), "success" end
	return L["not worth it"], "textMuted"
end

function UI.StillVerdictText(verdict, token)
	return "|c" .. ns.Theme.Hex(token) .. verdict .. "|r"
end

-- What to do with a row, in words (Core/WayVerdict.lua gives the answer; the words live here). "Off" has no word: the row is
-- dimmed. The tip says it in a sentence, with the planner's seconds when it counted any.
local VERDICT = {
	now = { "Now", false, "The arrow leads here. Finish it before you move on." },
	pass = { "If passing", "textMuted", "Close to your path. Do it only if you walk past it, then keep going to the goal." },
	later = { "Later", "textMuted", "It fits on a later leg of your route. Leave it for now." },
}

function UI.WayVerdict(v)
	local W = ns.WayVerdict
	if not (on() and W) then return nil end
	local key, secs = W.Of(v)
	local d = key and VERDICT[key]
	if not d then return nil end
	local tip = L[d[3]]
	if secs and secs > 0 then tip = tip .. " " .. L["About %d s."]:format(secs) end
	return L[d[1]], d[2] or (UI.WayToken()), tip
end

-- The row's line under it: "Now · then -> Vrang Wildgore" ("Now · the arrow leads here" with no guide goal), "If passing · +120 s", "Later · on the way to Marshal McBride · +4 s".
-- `wayToName` is the guide stop a later row leads on to (the work is done before it) (Engine Own.wayList). A row that says nothing (UI.WayVerdict nil) gets nil, so
-- its own words stay.
function UI.WayLine(v)
	-- A row with words of its own (a stranded hand-in, a pick-up for a later guide: v.hereSub) keeps them.
	if type(v) ~= "table" or v.hereSub then return nil end
	local word, token = UI.WayVerdict(v)
	if not word then return nil end
	local key, secs = ns.WayVerdict.Of(v)
	local parts = { "|c" .. ns.Theme.Hex(token) .. word .. "|r" }
	if key == "now" then
		-- The arrow leads here, and then on to the guide's goal (Engine.WayNext): the line says where it goes next.
		local onTo = goalName("WayNext")
		parts[2] = onTo and L["then %s"]:format(ns.Theme.Arrow() .. " " .. onTo) or L["the arrow leads here"]
	end
	if key == "later" and v.wayToName then parts[#parts + 1] = L["on the way to %s"]:format(v.wayToName) end
	if secs and secs > 0 and not v.wayWide then parts[#parts + 1] = L["+%d s"]:format(secs) end
	return table.concat(parts, " \194\183 ")
end
