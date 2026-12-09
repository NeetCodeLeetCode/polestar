-- The Course's one rule for "the player walked away" (fork): every planner that holds something for the player (the
-- arrow that takes objectives, the step reorder) hands it back when the player gets farther from it than they have been.
-- The rule lives here, once, so the planners cannot drift apart: the same yards, the same nearest approach, the same
-- reset when what is held changes.
--
-- A planner measures yards to the ground its held thing is worked on (a camp counts to its edge, 0 inside, and for a
-- step the nearest of its open goals: Own.hereGoalEdge), and asks:
--
--   Reach.Away(min, count, d, n) -> min, count, away
--     min, count  what the planner kept: the nearest the player got, and how many places that was measured to (nil at first)
--     d, n        yards to the ground now, and how many places it counts (a goal done or one more open: n changes)
--     away        d is more than Reach.DEVIATE yards past the nearest approach
--
-- The planner then rests what it held (Course.Walked, or its own rest) and tells why. The scenario rules check the
-- promise on every planner at once (tests/lua/scenario_rules.lua: SCN.AT is Reach.DEVIATE less a margin).

local ADDON, ns = ...
local Reach = {}
ns.Course.Reach = Reach

Reach.DEVIATE = 60 -- yards past the nearest the player got to what a planner holds that hand it back

function Reach.Away(min, count, d, n)
	-- A new place set (a goal done, one more open) measures from the start: its nearest edge can be farther than the old one.
	if min == nil or n ~= count or d < min then min, count = d, n end
	return min, count, d > min + Reach.DEVIATE
end
