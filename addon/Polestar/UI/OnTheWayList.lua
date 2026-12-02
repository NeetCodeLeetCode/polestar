-- The On the way list (fork, switch fork.onTheWayList): the guide window's While you're here panel, its row toast and
-- its map tooltips are named "On the way". The rows themselves come from Engine.GetWhileHereList (Own.wayList: walking
-- order, the line under each row, the rows off the route dimmed). This file holds only the words the maintainer's
-- panel, toast and map pins read, so their files change by one call each.
--
--   UI.WayLabel() -> text          "On the way" with the switch on, else "While you're here"
--   UI.WayTipLabel() -> text       the same with a colon, for a tooltip's head

local ADDON, ns = ...
local UI, L = ns.UI, ns.L

local function on() return ns.Fork ~= nil and ns.Fork.On("onTheWayList") end

function UI.WayLabel()
	return on() and L["On the way"] or L["While you're here"]
end

function UI.WayTipLabel()
	return on() and L["On the way:"] or L["While you're here:"]
end
