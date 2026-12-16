//! Quests that share an item count the bags as the game does (tests/lua/arrow_player.lua, creditItem). The Blasted
//! Lands bloodmages give five quests that ask for the same parts. The engine counts one stack against every quest
//! still in the log (Engine.lua, Own.sharedCollect), so a line is done once the bags hold the sum. The game's quest log
//! counts the same stack for each quest. Before the fix the simulated quest log filled only the line the arrow led to:
//! the other quests read unready at the bloodmages, and the hand-in was forced through or the arrow went back.

use super::engine_scenarios::{play, Scene};
use serde_json::Value;

const HINTERLANDS: &str = "forever/horde/40-50/05-the-hinterlands";
const BLOODMAGES: [u64; 5] = [2581, 2583, 2585, 2601, 2603];

/// Plays the guide from its first "The bloodmages" step (the accepts), as a level 48 orc warrior.
fn bloodmages() -> Value {
	let mut s = Scene::new("Horde", "Orc", "WARRIOR", 48, HINTERLANDS);
	s.seconds = 7200;
	s.events = r#"{ { at = 0, kind = "call", fn = function()
	for i, st in ipairs(E.GetGuide().steps) do
		if st.title == "The bloodmages" then
			E.Goto(i)
			local g = st.goals[1]
			stub.world.moveTo(g.map, g.x, g.y)
			break
		end
	end
end } }"#
		.into();
	play(&s)
}

#[test]
fn the_bloodmages_quests_read_ready_from_the_shared_parts_and_no_hand_in_is_forced() {
	let m = bloodmages();
	let done: Vec<u64> = m["quests"].as_array().map_or(vec![], |a| a.iter().filter_map(Value::as_u64).collect());
	for q in BLOODMAGES {
		assert!(done.contains(&q), "quest {q} handed in: {done:?}");
	}
	assert!(m["forcedTurnins"].is_null(), "hand-ins the game refuses: {} ({})", m["forcedTurnins"], m["forced"]);
	assert!(m["stuck"].is_null(), "stuck: {}", m["stuck"]);
}
