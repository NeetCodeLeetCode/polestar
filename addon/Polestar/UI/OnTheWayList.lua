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
--   UI.WayMark(row, v)             the row the arrow leads to wears the detour colour's stripe, taken by itself or clicked
--                                  (UI.WayHeld; v nil: a row of another kind)

local ADDON, ns = ...
local UI, L, W = ns.UI, ns.L, ns.Widgets

local STRIPE = 3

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
