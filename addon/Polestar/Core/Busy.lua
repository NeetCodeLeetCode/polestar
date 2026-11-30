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
