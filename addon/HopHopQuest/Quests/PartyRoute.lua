local _, ns = ...

-- Party keeps one route (fork, switch fork.partyOneRoute): with a party member nearby whose progress party sync has,
-- the planners keep to what the party shares. One rule for "is the party here, and is this its work":
--   * the step reorder (Core/Engine.lua Own.orderPoll) shows the guide's own order, which every member's guide has;
--   * the arrow that takes objectives (Own.hereAutoAim) takes only lines of quests a member nearby has too, and pick-ups;
--   * Next stop (UI/NextStopCard.lua) asks before a trip or a guide switch, even with Autopilot's hands off.
-- A member is nearby in your zone, or where the client does not say (Party.Near). The reasons the planners write name
-- nobody: they go into the routing report.

local PartyRoute = {}
ns.PartyRoute = PartyRoute

local function on()
	return ns.Fork ~= nil and ns.Fork.On("partyOneRoute")
end

-- The members nearby, or nil: none, solo, or the switch off.
function PartyRoute.Near()
	local P = ns.Party
	if not (on() and P and P.Near) then return nil end
	local near = P.Near()
	return #near > 0 and near or nil
end

-- Whether the party keeps one route now: a member is nearby.
function PartyRoute.Together()
	return PartyRoute.Near() ~= nil
end

-- Whether quest q is the party's work: a member of `near` (PartyRoute.Near) has q in their log. True with nobody near.
function PartyRoute.Shares(q, near)
	if not near then return true end
	for _, m in ipairs(near) do
		if m.quests and m.quests[q] then return true end
	end
	return false
end
