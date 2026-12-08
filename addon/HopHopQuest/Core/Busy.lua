-- Busy (fork, switch fork.holdWhenBusy): the one answer to "can the player act on a suggestion now". The cards that
-- suggest a change of plan (Next stop, the first-login Reroute card, Route advice) wait while the player is dead, in an
-- instance, on a timed quest, escorting, or casting a Hearthstone. The arrow that takes nearby objectives and the step
-- reorder already wait on the same list (Engine.lua Own.hereBlocked); this reads that list, so the two do not drift.
-- A taxi is the flight hold's (Core/FlightHold.lua, its own switch), and combat and a hidden window stay with the cards.
--
--   Busy.On() -> bool              the switch
--   Busy.Why() -> reason | nil     why a suggestion waits now ("dead", "instance", "timed quest", "escort", "hearthing"),
--                                  nil when it can show (or the switch is off)
--   Busy.RETRY                     seconds a card with no ticker of its own waits before it looks again
--   Busy.CardWaits(kind) -> reason | nil   the one rule for "may a heads-up card show now": HopHopQuest hidden or paused,
--                                  combat (Compat.InCombat), a flight (FlightHold.Aloft), Busy.Why, or another card up
--                                  ("card"; a card of the same `kind` is the caller's own and does not count)
--   Busy.Later(key, fn)            run fn once the cards may show again (one wait per key; the latest fn wins)

local ADDON, ns = ...

local Busy = {}
ns.Busy = Busy

Busy.RETRY = 5

function Busy.On() return ns.Fork ~= nil and ns.Fork.On("holdWhenBusy") end

function Busy.Why()
	if not Busy.On() then return nil end
	local E = ns.Engine
	local why = E and E.Blocked and E.Blocked()
	if why and why ~= "flight" then return why end
	return nil
end

-- Every card on the guide window (Next stop, Route advice, the dungeon offer, the class quest heads-up, the first-login
-- reroute) asks this one rule before it shows, so none shows in a fight and none replaces another's question. Before,
-- each card wrote its own list, and the class quest heads-up had none: a level-up from a kill showed it mid-fight, and
-- it replaced the card that was up (a trip's notice with its Back, a Route advice card already counted as told).
function Busy.CardWaits(kind)
	if (ns.Hidden and ns.Hidden()) or (ns.PauseHides and ns.PauseHides("nagging")) then return "hidden" end
	local C = ns.Compat
	if C and C.InCombat and C.InCombat() then return "combat" end
	if ns.FlightHold and ns.FlightHold.Aloft() then return "flight" end
	local why = Busy.Why()
	if why then return why end
	local T = ns.UI and ns.UI.ClassToast
	local cur = T and T.current
	if cur and (kind == nil or cur.kind ~= kind) then return "card" end
	return nil
end

local later = {}

local function look(key)
	if not later[key] then return end
	if Busy.CardWaits() then return ns.After(Busy.RETRY, function() look(key) end) end
	local fn = later[key]
	later[key] = nil
	fn()
end

function Busy.Later(key, fn)
	local queued = later[key] ~= nil
	later[key] = fn
	if not queued then ns.After(Busy.RETRY, function() look(key) end) end
end
