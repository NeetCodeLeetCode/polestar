//! Passed quests come back on the way (fork switch fork.passedWork, Own.passedWork and Own.leftOutOnWay in
//! addon/HopHopQuest/Core/Engine.lua). The Barrens report (Tauren Druid, level 22): Stolen Booty was in the log at 0 of
//! 2, but the route was past its step, so the crates never showed as While you're here work. Here the catch-up
//! leaves out a quest in the log that pays less than full XP and is a detour from the route ("log", #2620), and the
//! route passes its step. Standing by its place, its work is a While you're here candidate again; the switch off,
//! it is not. Real Core manifest, stub world.

use forge_addontest::{emitted, Addon, RunAddon, TEST_PACK, TEST_SOURCE};
use serde_json::{json, Value};

// A level-30 Human: Gather Rot Blossoms (24) pays 80% (6 below), The Night Watch (26) pays it all.
const WORLD: &str = r#"
local w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.moveTo(1429, 52, 50)
w.race, w.raceName, w.faction, w.class, w.className = "Human", "Human", "Alliance", "WARRIOR", "Warrior"
w.level = 30
w.onQuest(156, { { type = "item", required = 8, fulfilled = 0 } })
w.onQuest(57, { { type = "monster", required = 15, fulfilled = 1 } })
"#;

// The blossoms grow where the player stands (52,50); the Skeletal Horrors are far off (10,90), so the blossoms
// are a detour from the route's own work.
const GUIDE: &str = r#"
HopHopQuest.RegisterGuide({ id = "test/dusk", pack = "test", title = "Duskwood", faction = "Alliance", minLevel = 25, maxLevel = 32, steps = {
	{ goals = { { t = "accept", quest = 57, title = "The Night Watch", qlvl = 26 } } },
	{ goals = { { t = "accept", quest = 156, title = "Gather Rot Blossoms", qlvl = 24 } } },
	{ goals = { { t = "collect", item = 1598, itemName = "Rot Blossom", quest = 156, oi = 1, count = 8, map = 1429, x = 53, y = 50 } } },
	{ goals = { { t = "kill", target = "Skeletal Horror", npc = 202, quest = 57, oi = 1, count = 15, map = 1429, x = 10, y = 90 } } },
	{ goals = { { t = "turnin", quest = 156, title = "Gather Rot Blossoms" }, { t = "turnin", quest = 57, title = "The Night Watch" } } },
} })
"#;

// The live step and the While you're here candidates (step:index:kind:left, comma-separated), with `setup` run before
// the guide opens.
fn candidates(setup: &str) -> Value {
	candidates_in(GUIDE, setup)
}

fn candidates_in(guide: &str, setup: &str) -> Value {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: WORLD.to_string(),
		addons: vec![Addon::files("HopHopQuest", &["Core/Core.xml"])],
		saved: vec![("HopHopQuest".into(), "HopHopQuestDB = { schema = 1, settings = { behavior = { skipGrey = true } } }; HopHopQuestCharDB = nil".into())],
		script: format!(
			r#"{TEST_PACK}
{TEST_SOURCE}
{guide}
E = HopHopQuest.Engine
stub.login()
stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)
{setup}
E.SetGuide(nil); E.OpenTab("test/dusk", true, true); stub.advance(1.5)
local out = {{}}
for _, c in ipairs(E.GetWhileHereCandidates()) do out[#out + 1] = c.step .. ":" .. c.index .. ":" .. c.kind .. ":" .. c.left end
emit({{ at = E.GetStepIndex(), candidates = table.concat(out, ",") }})"#
		),
		..Default::default()
	})
	.remove(0)
}

#[test]
fn work_of_a_quest_in_the_log_the_route_passed_is_a_while_here_candidate_again_unless_its_switch_is_off() {
	let on = candidates("");
	// The catch-up left the blossoms out: the route passes step 3 for the Skeletal Horrors.
	assert_eq!(on["at"], 4, "{on}");
	assert_eq!(on["candidates"], "3:1:work:8", "the blossoms the player stands by: {on}");
	let off = candidates(r#"HopHopQuest.Set("fork.passedWork", false)"#);
	assert_eq!(off, json!({ "at": 4, "candidates": "" }), "My features > Passed quests come back on the way, off");
}

#[test]
fn passed_work_whose_quest_the_route_never_hands_in_stays_left() {
	// No hand-in of the blossoms ahead: finishing them would leave a done quest in the log for nothing.
	let guide = GUIDE.replace(r#"{ t = "turnin", quest = 156, title = "Gather Rot Blossoms" }, "#, "");
	assert_ne!(guide, GUIDE);
	assert_eq!(candidates_in(&guide, ""), json!({ "at": 4, "candidates": "" }));
}

#[test]
fn the_planner_counts_the_work_of_a_line_the_route_would_not_do_in_its_score_and_not_in_the_walking_limit() {
	// Two stops right on the way to the guide's stop, 400 and 600 yd along it: the first worth 5, the second worth 6
	// with 120 s of work (a passed step's kills, Core/StopPlanner.lua `work`). Scores are value for each minute of the
	// path's seconds plus the 10 s floor. The work counts in the score and the seconds, not in the 15 s walking limit.
	let out = emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		addons: vec![Addon::files("HopHopQuest", &["Core/Core.xml"])],
		script: r#"
local P = HopHopQuest.StopPlanner
P.x[1], P.y[1], P.value[1], P.work[1] = 0, 400, 5, 0
P.x[2], P.y[2], P.value[2], P.work[2] = 0, 600, 6, 120
P.gx[1], P.gy[1], P.gown[1] = 0, 1000, 0
local first, score, secs = P.Best(2, 1, 0, 0, 1.25 / 7, 10, 15)
emit({ first, math.floor(score + 0.5), math.floor(secs + 0.5), math.floor(P.secs[2] + 0.5) })
P.work[2] = 0
first, score, secs = P.Best(2, 1, 0, 0, 1.25 / 7, 10, 15)
emit({ first, math.floor(score + 0.5), math.floor(secs + 0.5) })"#
			.into(),
		..Default::default()
	});
	// With the work: the first stop alone (5 a 10 s minute: 30); both together score 11 for 130 s (5), the second
	// alone 6 for 130 s, and its 120 s still fit the walking limit. Without it: both together, 11 for 10 s (66).
	assert_eq!(out[0], json!([1, 30, 0, 120]), "{out:?}");
	assert_eq!(out[1], json!([1, 66, 0]), "{out:?}");
}

// The seconds of work the arrow that takes objectives adds for a line the route would not do (Own.hereWork,
// Course.Score): every unit the quest still needs at the codex's 15 s, so eight blossoms cost 120 s and one costs 15 s,
// whatever the kind of work. It is what the Course log's offer shows as `work`.
fn aim_work(fulfilled: u32) -> Value {
	aim_work_with(fulfilled, "")
}

// `more`: other objectives of the same quest, after the blossoms (Lua table entries).
fn aim_work_with(fulfilled: u32, more: &str) -> Value {
	let setup = format!(
		r#"w = stub.world; w.onQuest(156, {{ {{ type = "item", required = 8, fulfilled = {fulfilled} }}, {more} }}); stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)
HopHopQuest.Set("behavior.whileHereAim", true); stub.advance(0.6)"#
	);
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: WORLD.to_string(),
		addons: vec![Addon::files("HopHopQuest", &["Core/Core.xml"])],
		saved: vec![("HopHopQuest".into(), "HopHopQuestDB = { schema = 1, settings = { behavior = { skipGrey = true } } }; HopHopQuestCharDB = nil".into())],
		script: format!(
			r#"{TEST_PACK}
{TEST_SOURCE}
{GUIDE}
E = HopHopQuest.Engine
stub.login()
stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)
E.SetGuide(nil); E.OpenTab("test/dusk", true, true); stub.advance(1.5)
{setup}
for _ = 1, 4 do stub.advance(1.2) end
local last = HopHopQuest.Course.Last("aim")
local offer = last and last.offers and last.offers[1]
emit({{ why = last and last.why, work = offer and offer.work, id = offer and offer.id }})"#
		),
		..Default::default()
	})
	.remove(0)
}

#[test]
fn the_arrow_counts_the_work_of_every_unit_a_line_off_the_route_still_needs() {
	let eight = aim_work(0);
	assert_eq!((&eight["id"], &eight["work"]), (&json!("q:156:work"), &json!(120)), "eight blossoms to gather: {eight}");
	let one = aim_work(7);
	assert_eq!(one["work"], 15, "one blossom to gather: {one}");
}

// A line is one objective: its value is its share of the quest's XP (Own.hereValue splits the XP over the objectives
// left), so its work is that objective's units alone. Before, the blossoms' line also counted the six wolves of the
// quest's other objective (240 s for half the XP), so the arrow passed up lines of quests with two objectives.
#[test]
fn a_lines_work_is_its_own_objective_not_the_whole_quest() {
	let two = aim_work_with(0, r#"{ type = "monster", required = 6, fulfilled = 0 }"#);
	assert_eq!((&two["id"], &two["work"]), (&json!("q:156:work"), &json!(120)), "eight blossoms, the wolves are another line: {two}");
}
