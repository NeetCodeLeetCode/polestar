//! The scenario kit: a simulated evening of play, replayed against the real route code, with rules checked on every
//! frame (tests/lua/scenario.lua and tests/lua/scenario_rules.lua). A test builds a guide, lists timed events (a
//! fight, a death, a flight, quest progress, a setting flipped, a click on Skip) and gets back the rules that broke.
//!
//! ```ignore
//! let out = scenario::play(&scenario::on_the_way_guide(), "", r#"{ { at = 20, kind = "fight", secs = 8 } }"#, 90);
//! assert_eq!(out, Vec::<String>::new());
//! ```
//!
//! The world is the one of ui-on-the-way.rs: Elwynn is 3000 yd across and 2000 yd high, the wolves (the live step)
//! are far south and the vermin of a later step lie on the way there. To add a rule, add one `SCN.rule` to
//! tests/lua/scenario_rules.lua: every scenario checks it at once.

use crate::{emitted, Addon, RunAddon, TEST_PACK, TEST_SOURCE};

/// Lua defining the kit (`SCN`) and its rules. Run it in `script` after the guide is set and the player has logged in.
/// Read from the checkout the tests run in, not baked in when they are built.
pub static SCENARIO: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| format!("{}\n{}", read("tests/lua/scenario.lua"), read("tests/lua/scenario_rules.lua")));

fn read(rel: &str) -> String {
	let file = crate::run::root().join(rel);
	std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
}

/// Elwynn Forest with the player at the road, level 5, and the two quests of the guide below in the log.
pub const WORLD: &str = r#"
local w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.level = 5
w.zone, w.subzone = "Elwynn Forest", ""
w.moveTo(1429, 47.6, 45.1)
w.onQuest(33, { 8 }, "Wolves Across the Border")
w.onQuest(7, { { required = 10, fulfilled = 8 } }, "Kobold Camp Cleanup")
"#;

/// The wolves 800 yd south of the player (the live step), three goto steps at them, then the vermin 500 yd south of
/// the player: on the way, past the guide's next stops. `QUEST` maps a goal's "step:goal" to its quest.
pub fn on_the_way_guide() -> String {
	guide_with_vermin("x = 47.6, y = 70")
}

/// The same guide with the vermin 150 yd east of the way: a detour of about 33 s, so the Route now strip shows while
/// the arrow leads there. Set `behavior.whileHereAimSeconds` to 60 (see [`TAKE_DETOURS`]) for the arrow to take it.
pub fn off_the_way_guide() -> String {
	guide_with_vermin("x = 52.6, y = 70")
}

/// Setup Lua: the arrow takes objectives up to 60 s out of the way.
pub const TAKE_DETOURS: &str = r#"Polestar.Set("behavior.whileHereAimSeconds", 60); stub.advance(0.6)"#;

/// The vermin off the way as a camp: a spot 40 yd across at (52.6, 70), 150 yd east of the way. A player can work its
/// far side, 90 yd west of the centre, and still be on the objective.
pub fn camp_guide() -> String {
	guide_with_vermin("x = 52.6, y = 70, spots = { { x = 52.6, y = 70, r = 40 } }")
}

/// Setup Lua: Autopilot's whole mode, with its levers (the live order, the step reorder, the arrow's objectives). The
/// vermin come as a step of the mode's own order, so the arrow holds no line for them.
pub const AUTOPILOT_ON: &str = r#"Polestar.Set("behavior.fastestXp", true); stub.advance(0.6)"#;

/// Setup Lua: Autopilot's hands off alone (Core/Hands.lua), with none of the mode's levers, so the arrow still leads
/// the vermin as a line it took, as in the tests of ui-on-the-way.rs.
pub const HANDS_OFF: &str = r#"Polestar.FastestXP.On = function() return true end; Polestar.Fire("SETTING_CHANGED", "behavior.fastestXp"); stub.advance(0.6)"#;

fn guide_with_vermin(place: &str) -> String {
	format!(
		r#"
Polestar.RegisterGuide({{
	id = "test/way", pack = "test", title = "Way", minLevel = 1, maxLevel = 10,
	steps = {{
		{{ title = "Wolves", goals = {{ {{ t = "kill", target = "Young Wolf", npc = 299, count = 8, quest = 33, oi = 1, map = 1429, x = 47.6, y = 85 }} }} }},
		{{ title = "Stay", goals = {{ {{ t = "goto", map = 1429, x = 47.6, y = 85, r = 10 }} }} }},
		{{ title = "Stay", goals = {{ {{ t = "goto", map = 1429, x = 47.6, y = 85, r = 10 }} }} }},
		{{ title = "Stay", goals = {{ {{ t = "goto", map = 1429, x = 47.6, y = 85, r = 10 }} }} }},
		{{ title = "Vermin", goals = {{ {{ t = "kill", target = "Kobold Vermin", npc = 6, count = 10, quest = 7, oi = 1, map = 1429, {place} }} }} }},
	}},
}})
QUEST = {{ ["1:1"] = 33, ["5:1"] = 7 }}
"#
	)
}

/// What a play found: the rules that broke, one line each (empty: nothing broke), and what the play covered
/// (`held` and `strip`: frames with a line held and the Route now strip shown, `places`: the arrow's places in order,
/// `closed`: the quests whose work ended).
pub struct Played {
	pub broke: Vec<String>,
	pub stats: serde_json::Value,
}

/// Plays a scenario on the full addon and returns what the rules found, one line each (empty: nothing broke).
/// `setup` is Lua run before the play (settings), `events` a Lua list of events (see tests/lua/scenario.lua),
/// `seconds` the length. The failure line is followed by the frames around it.
pub fn play(guide: &str, setup: &str, events: &str, seconds: u32) -> Vec<String> {
	played(guide, setup, &format!("events = {events}"), seconds).broke
}

/// [`play`] with the rest of the options of `SCN.play` given as Lua (`events = ..., seed = 3`), and the coverage.
pub fn played(guide: &str, setup: &str, options: &str, seconds: u32) -> Played {
	let script = [
		TEST_PACK,
		TEST_SOURCE,
		guide,
		"stub.login()",
		r#"stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)"#,
		r#"Polestar.Set("behavior.whileHereAim", true); stub.advance(0.6)"#,
		setup,
		SCENARIO.as_str(),
		&format!("local r = SCN.play({{ quest = QUEST, seconds = {seconds}, {options} }}); emit(SCN.report(r, 6)); emit(r.stats)"),
	]
	.join("\n");
	let out = emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: WORLD.into(),
		addons: vec![Addon::name("Polestar")],
		saved: vec![("Polestar".into(), r#"PolestarCharDB = { schema = 1, guide = "test/way" }"#.into())],
		script,
		..Default::default()
	});
	let broke = out[0].as_array().map(|a| a.as_slice()).unwrap_or(&[]).iter().map(|v| v.as_str().unwrap().to_string()).collect();
	Played { broke, stats: out[1].clone() }
}

/// Runs the rules over frames made by hand, in Lua (`{ fr(0, { ... }), fr(1, { ... }) }`, with `fr(t, fields)` filling
/// in a place at 50, 50): the tests of the rules themselves. `state` is a Lua table of what the scenario knew
/// (`{ closed = { [7] = 3 }, skipped = {} }`). Returns what each rule found, `rule: message`.
pub fn check(frames: &str, state: &str) -> Vec<String> {
	check_rules(frames, state, "nil")
}

/// [`check`] with the rules named (a Lua list, `{ "no-flip-flop" }`): the way to run a pending rule.
pub fn check_rules(frames: &str, state: &str, rules: &str) -> Vec<String> {
	let script = [
		SCENARIO.as_str(),
		"local function fr(t, o) o.t = t; o.x = o.x or 50; o.y = o.y or 50; o.stripSecs = o.stripSecs or 3; return o end",
		&format!("local out = {{}}; for _, v in ipairs(SCN.check({frames}, {state}, {rules})) do out[#out + 1] = v.rule .. \": \" .. v.msg end; emit(out)"),
	]
	.join("\n");
	let out = emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: WORLD.into(),
		addons: vec![Addon::files("Polestar", &["Core/Core.xml"])],
		saved: vec![("Polestar".into(), r#"PolestarCharDB = { schema = 1 }"#.into())],
		script,
		..Default::default()
	});
	out[0].as_array().map(|a| a.as_slice()).unwrap_or(&[]).iter().map(|v| v.as_str().unwrap().to_string()).collect()
}
