//! The While-here poll's route plans (Own.hereTick, Own.hereEstimate). The walk check of a hand-in, a pick-up, a
//! flight master, a gathering spot or a merchant plans routes (Nav.EstimateTravel). In a hub with many hand-ins the
//! checks of all of them ran in one poll, and every Own.HERE_RECHECK seconds the ones turned away came up for a second
//! look at the same time: nine routes in one poll, the longest poll of the STV report of 2026-12-05 (348 slow polls,
//! the longest 70 ms). The one gate (Own.hereRouteDue) ends a poll's candidate checks once one candidate has planned.

use super::realworld::{run_with, Char};

/// A candidate's walk check asks the router three times (there, on to the waypoint, the waypoint straight): the most one
/// poll may plan with the gate.
const PLANS_A_POLL: u64 = 3;

#[test]
fn a_poll_in_a_hub_of_hand_ins_plans_the_routes_of_one_candidate_and_the_lines_still_show() {
	let c = Char { faction: "Horde", race: "Orc", class: "SHAMAN", level: 20, at: (1413, 52.4, 30.5) };
	let out = run_with(
		&c,
		&["stub_world.lua"],
		r#"
local E, w = HopHopQuest.Engine, stub.world
E.SetGuide("forever/horde/02-the-barrens"); stub.advance(1)
local g = E.GetGuide()
local n, seen = 0, {}
-- Thirty quests of the guide's later steps, finished in the log: their hand-ins are the candidates.
for s, step in ipairs(g.steps) do
	for _, goal in ipairs(step.goals or {}) do
		if goal.t == "turnin" and goal.quest and not seen[goal.quest] and s > 5 and n < 30 then
			seen[goal.quest] = true
			w.onQuest(goal.quest, { { required = 1, fulfilled = 1 } }, "Q" .. goal.quest)
			n = n + 1
		end
	end
end
stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)
-- The routes planned: each call of the router's planner (an answer kept from the last seconds plans nothing).
local planned = 0
local plan = HopHopQuest.Nav.PlanRoute
HopHopQuest.Nav.PlanRoute = function(...) planned = planned + 1 return plan(...) end
local most, shown, total = 0, 0, 0
for i = 1, 400 do
	local before = planned
	w.moveTo(1413, 52.4 + (i % 40) * 0.1, 30.5 + (i % 30) * 0.1)
	stub.advance(0.5)
	local made = planned - before
	total = total + made
	if made > most then most = made end
	local lines = #E.GetWhileHereList(true)
	if lines > shown then shown = lines end
end
emit({ quests = n, most = most, total = total, shown = shown })
"#,
	);
	let r = &out[0];
	assert_eq!(r["quests"], 30, "the hub has its hand-ins: {r}");
	let most = r["most"].as_u64().unwrap();
	assert!(most <= PLANS_A_POLL, "one poll planned {most} routes, at most {PLANS_A_POLL} (one candidate's walk check): {r}");
	assert!(r["shown"].as_u64().unwrap() >= 1, "the hand-ins still show as lines: {r}");
}
