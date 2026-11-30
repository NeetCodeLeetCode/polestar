-- Hands off (fork, switch fork.autopilotHands): with Autopilot on, the route decides and the screen informs. The one
-- answer to "does Autopilot ask the player to choose here". The panels and cards that ask a player to pick between
-- route lines (the While you're here rows of objectives, hand-ins and pick-ups, the On the way toast, the Route
-- advice card) read it and stay quiet; the arrow and the Route now strip already say what the route does.
-- With Autopilot off, or the switch off, nothing here changes anything.
--
--   Hands.On() -> bool           Autopilot is on and the switch is on
--   Hands.HidesLine(kind, line) -> bool  a While you're here line of this kind is a route choice the arrow already
--                                makes (only while the arrow takes nearby objectives, else nothing would take it);
--                                `line` is the Engine's entry, for tests that hide one line
--   Hands.QUIET                  the words the report gives for a card or toast that stayed quiet because of it

local ADDON, ns = ...

local Hands = {}
ns.Hands = Hands

Hands.QUIET = "Autopilot decides: the arrow and the Route now strip say where the route goes"

function Hands.On()
	if not (ns.Fork and ns.Fork.On("autopilotHands")) then return false end
	return ns.FastestXP ~= nil and ns.FastestXP.On() == true
end

function Hands.HidesLine(kind)
	if not Hands.On() or ns.Get("behavior.whileHereAim") ~= true then return false end
	local E = ns.Engine
	return E ~= nil and E.IsRouteKind ~= nil and E.IsRouteKind(kind) == true
end
