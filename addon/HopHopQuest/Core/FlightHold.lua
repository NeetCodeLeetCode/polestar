-- Flight hold (fork, switch fork.holdOnFlights): while the player rides a flight master's taxi, the fork's notices
-- that suggest a change of plan wait: the Next stop card (UI/NextStopCard.lua), the first-login Reroute card (the same
-- file), the Route advice card (UI/RouteAdviceCard.lua) and the On the way toast (Core/OnTheWay.lua). The player
-- flies over the land; nothing there can be done yet. The arrow that takes nearby objectives and the While you're
-- here lines already wait on a taxi (Engine Own.hereBlocked).
--
-- Once after each landing, FlightHold.SETTLE seconds on (the position and the zone have settled), every function
-- registered with FlightHold.OnLanding runs one look. That look judges from the landing spot, with the card's own
-- rules, so a notice shows only when it still applies there. A flight that went on to another taxi has no landing.
--
--   FlightHold.On() -> bool        the switch
--   FlightHold.Aloft() -> bool     the switch is on and the player is on a taxi
--   FlightHold.OnLanding(fn)       run fn once after each landing
--   FlightHold.SETTLE              seconds from the landing to the look
--
-- The landing is the flight timer's FLIGHT_ENDED (Maps/FlightTimer.lua), which fires for every taxi.

local ADDON, ns = ...

local FH = {}
ns.FlightHold = FH

FH.SETTLE = 3

local waiting = {}

function FH.On() return ns.Fork ~= nil and ns.Fork.On("holdOnFlights") end

function FH.Aloft()
	if not FH.On() then return false end
	local C = ns.Compat
	return C ~= nil and C.IsOnTaxi ~= nil and C.IsOnTaxi() or false
end

function FH.OnLanding(fn)
	waiting[#waiting + 1] = fn
end

local function landed()
	if not FH.On() or FH.Aloft() then return end
	for i = 1, #waiting do waiting[i]() end
end

ns.On("FLIGHT_ENDED", function() ns.After(FH.SETTLE, landed) end)
