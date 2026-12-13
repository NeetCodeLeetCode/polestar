//! Scenario simulator for Fastest XP: a player that follows only the arrow plays the shipped guides on the stub
//! world with a clock, XP and levels (tests/lua/arrow_player.lua), under many seeded scenarios, and the run is
//! measured: XP for each minute against the guide's order, the arrow's reversals, stuck states, rules broken
//! (an accept taken before its prerequisite), and the CPU and memory of the updates. Every scenario is named by
//! its seed, so a failure is a repro: run the test with `SCENARIO_SEED=<n>`.

use super::engine_live_speed::Rng;
use forge_addontest::arrowplayer::{ARROW_PLAYER, SIM_TRAVEL};
use forge_addontest::{emitted, Addon, RunAddon};
use serde_json::Value;

/// One character, one guide, one set of settings and a list of events.
#[derive(Clone)]
pub(crate) struct Scene {
	pub faction: &'static str,
	pub race: &'static str,
	pub class: &'static str,
	pub level: u32,
	pub guide: &'static str,
	/// `key = value` Lua pairs written before the run: ("behavior.whileHereAim", "true").
	pub settings: Vec<(&'static str, &'static str)>,
	/// Lua table text of events, see tests/lua/arrow_player.lua.
	pub events: String,
	pub seconds: u32,
	pub stop_level: u32,
	pub hardcore: bool,
	pub mount: bool,
	/// Lua run after the settings, before the player starts.
	pub lua: String,
	/// Trace why the engine chose each arrow (its routing report).
	pub explain: bool,
	/// A character that played before (engine-returning.rs): `world` sets its level, quests and place before the
	/// login, the player starts where it stands, and the guide is the one the addon suggests first when `guide` is
	/// SUGGEST.
	pub returning: bool,
	/// Lua run before the login of a returning character, with SIM_TRAVEL loaded (tests/lua/sim_travel.lua).
	pub world: String,
	/// More options of ARROW.run, as Lua table fields: "snapAt = 34, known = { 1, 2 },".
	pub opts: String,
	/// No saved variables: HopHopQuest's first install on the account, with today's defaults (Skip grey quests on).
	pub first_install: bool,
	/// A Codex pack's Lua (CodexPack.stub_lua): the whole addon plays with it, Next stop and the Codex lookups
	/// included, in place of Core.xml alone (realworld.rs). The Lua global EXTRA, when set, comes back as `extra`,
	/// after its `finish(m)` when it has one.
	pub codex: Option<String>,
}

/// The guide the addon suggests first (Guides.Suggest), opened as a player who clicks the first suggestion does.
pub(crate) const SUGGEST: &str = "suggest";
/// The guide the addon opened by itself at the login (behavior.autoSelectGuide: Engine.StartingGuide), kept.
pub(crate) const LOGIN: &str = "login";
/// The guide of the area a returning character wandered into (engine-returning.rs: WANDER.guide).
pub(crate) const WANDER: &str = "wander";

impl Scene {
	pub fn new(faction: &'static str, race: &'static str, class: &'static str, level: u32, guide: &'static str) -> Scene {
		// Mounted from level 40, as players are (SCENARIO_MOUNT=0: on foot).
		let mount = std::env::var("SCENARIO_MOUNT").map_or(true, |v| v != "0");
		Scene {
			faction,
			race,
			class,
			level,
			guide,
			settings: vec![],
			events: "{}".into(),
			seconds: 1800,
			stop_level: 0,
			hardcore: false,
			mount,
			lua: String::new(),
			explain: false,
			returning: false,
			world: String::new(),
			opts: String::new(),
			first_install: false,
			codex: None,
		}
	}
	pub fn with(mut self, settings: &[(&'static str, &'static str)]) -> Scene {
		self.settings.extend_from_slice(settings);
		self
	}
}

pub(crate) const FASTEST: &[(&str, &str)] = &[("behavior.fastestXp", "true")];

// Death and a map-aware moveTo: the engine reads UnitIsDeadOrGhost when it loads, so the override is in `before`.
const PRELUDE: &str = r#"
DEAD = false
function UnitIsDeadOrGhost(unit) return unit == "player" and DEAD end
"#;

/// Plays the scene and returns the metrics table of ARROW.run.
pub(crate) fn play(s: &Scene) -> Value {
	let dir = forge_addontest::run::addons_dir();
	let guides = if s.faction == "Horde" { "HopHopQuest_Guides_Horde" } else { "HopHopQuest_Guides_Alliance" };
	let set: String = s.settings.iter().map(|(k, v)| format!("HopHopQuest.Set(\"{k}\", {v}); stub.advance(0.3)\n")).collect();
	// A fork switch is also in the saved settings, for a feature that reads it as its guide registers (guide order).
	let fork: String = s.settings.iter().filter_map(|(k, v)| k.strip_prefix("fork.").map(|id| format!("{id} = {v}, "))).collect();
	let stop = if s.stop_level > 0 { format!("level = {},", s.stop_level) } else { String::new() };
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: format!(
			r#"local w = stub.world
w.race, w.faction, w.class, w.className, w.level = "{}", "{}", "{}", "{}", {}
w.xp, w.xpMax = 0, 400
hardcoreOn = {}
C_GameRules = {{ IsHardcoreActive = function() return hardcoreOn end }}
{PRELUDE}
{}"#,
			s.race,
			s.faction,
			s.class,
			s.class,
			s.level,
			s.hardcore,
			s.codex.as_deref().unwrap_or("")
		),
		addons: vec![
			if s.codex.is_some() { Addon::name("HopHopQuest") } else { Addon::files("HopHopQuest", &["Core/Core.xml", "Theme/Theme.xml", "Nav/Nav.xml"]) },
			Addon::dir("HopHopQuest_Guides", dir.join("HopHopQuest_Guides")),
			Addon::dir(guides, dir.join(guides)),
		],
		saved: if s.first_install {
			vec![]
		} else {
			vec![("HopHopQuest".into(), format!("HopHopQuestDB = {{ schema = 1, settings = {{ behavior = {{ suggestFrom = \"guides\" }}, fork = {{ {fork} }} }} }}"))]
		},
		script: format!(
			r#"
E = HopHopQuest.Engine
for id, b in pairs(HopHopQuest.MapFrames.era) do stub.world.addMap(id, b) end
do
	local w, move = stub.world, stub.world.moveTo
	w.moveTo = function(map, x, y, z)
		move(map, x, y, z)
		-- The zone text follows the map (era frames carry no names: the map id stands in), as the client's does.
		local m = w.maps[map]
		local name = m and m.name and m.name ~= "" and m.name or ("Map " .. tostring(map))
		if map ~= ZONEMAP then ZONEMAP = map; if name ~= w.zone then w.setZone(name, "") end end
	end
end
{early}
stub.login(); stub.advance(0.25)
{codex}
HopHopQuest.Set("behavior.guideEnd", "continue")
{set}
{lua}
{open}
stub.fire("QUEST_LOG_UPDATE"); stub.advance(11)
if not {returning} then -- the player stands at the first place of the guide
	local g = E.GetGuide()
	for _, st in ipairs(g.steps) do
		local goal = st.goals[1]
		if goal and goal.map and goal.x then stub.world.moveTo(goal.map, goal.x, goal.y); break end
	end
	stub.advance(2)
end
{player}
local m = ARROW.run({{ seconds = {seconds}, {stop} mount = {mount}, explain = {explain}, events = {events}, {opts} }})
if EXTRA and EXTRA.finish then EXTRA.finish(m); EXTRA.finish = nil end
m.extra = EXTRA
emit(m)
"#,
			open = if s.guide == SUGGEST {
				"E.SetGuide(HopHopQuest.Guides.Suggest()); stub.advance(0.25)".to_string()
			} else if s.guide == LOGIN {
				String::new()
			} else if s.guide == WANDER {
				"E.SetGuide(WANDER.guide); stub.advance(0.25)".to_string()
			} else {
				format!("E.SetGuide(\"{}\"); stub.advance(0.25)", s.guide)
			},
			returning = s.returning,
			codex = if s.codex.is_some() { "HopHopQuest.Codex.Load(); stub.advance(1)" } else { "" },
			// A returning character's state is in place before the login, as the game has it for an addon new to it.
			early = if s.returning { format!("{}\n{}", SIM_TRAVEL.as_str(), s.world) } else { String::new() },
			player = ARROW_PLAYER.as_str(),
			opts = s.opts,
			lua = s.lua,
			explain = s.explain,
			seconds = s.seconds,
			mount = s.mount,
			events = s.events,
		),
		..Default::default()
	})
	.remove(0)
}

fn num(v: &Value, k: &str) -> f64 {
	v[k].as_f64().unwrap_or(0.0)
}

fn summary(name: &str, m: &Value) -> String {
	format!(
		"{name}: {}s, level {} (from {}), xp {} ({:.0}/min), {} yd, {} hand-ins, {} kills, {} jumps, {} reversals, stuck {}, breaks {}, cpu max {:.0} ms, mem {:+.0} KB, guide {} step {}",
		num(m, "seconds"),
		num(m, "level"),
		num(m, "level0"),
		num(m, "xp"),
		num(m, "xpPerMin"),
		num(m, "yards"),
		num(m, "handins"),
		num(m, "kills"),
		num(m, "jumps"),
		num(m, "reversals"),
		!m["stuck"].is_null(),
		m["breaks"].as_array().map_or(0, |a| a.len()),
		num(m, "cpuMax") * 1000.0,
		num(m, "mem"),
		m["guide"],
		m["step"],
	)
}

/// The characters: (name, faction, race, class, level, guide). Every start of the shipped guides, then a guide of each band.
pub(crate) const CHARS: &[(&str, &str, &str, &str, u32, &str)] = &[
	("orc-warrior-1", "Horde", "Orc", "WARRIOR", 1, "forever/horde/orc/01-durotar"),
	("tauren-druid-1", "Horde", "Tauren", "DRUID", 1, "forever/horde/tauren/01-mulgore"),
	("undead-mage-1", "Horde", "Undead", "MAGE", 1, "forever/horde/undead/01-tirisfal-glades"),
	("troll-priest-1", "Horde", "Troll", "PRIEST", 1, "forever/horde/troll/01-durotar"),
	("human-paladin-1", "Alliance", "Human", "PALADIN", 1, "forever/alliance/human/01-elwynn-forest"),
	("dwarf-hunter-1", "Alliance", "Dwarf", "HUNTER", 1, "forever/alliance/dwarf/01-dun-morogh"),
	("nightelf-rogue-1", "Alliance", "NightElf", "ROGUE", 1, "forever/alliance/nightelf/01-teldrassil"),
	("gnome-warlock-1", "Alliance", "Gnome", "WARLOCK", 1, "forever/alliance/gnome/01-dun-morogh"),
	("orc-shaman-12", "Horde", "Orc", "SHAMAN", 12, "forever/horde/02-the-barrens"),
	("human-warrior-15", "Alliance", "Human", "WARRIOR", 15, "forever/alliance/04-redridge-mountains"),
	("troll-hunter-22", "Horde", "Troll", "HUNTER", 22, "forever/horde/07-ashenvale"),
	("dwarf-priest-31", "Alliance", "Dwarf", "PRIEST", 31, "forever/alliance/30-40/01-hillsbrad-foothills"),
	("undead-warlock-33", "Horde", "Undead", "WARLOCK", 33, "forever/horde/30-40/03-stranglethorn-vale"),
	("human-mage-42", "Alliance", "Human", "MAGE", 42, "forever/alliance/40-50/04-tanaris"),
	("orc-rogue-52", "Horde", "Orc", "ROGUE", 52, "forever/horde/50-60/01-un-goro-crater"),
];

/// Life: random events for `secs` seconds from `seed`, a gap of about 10 minutes between them. `kinds` picks from
/// "die", "wander", "afk", "abandon", "level", "recalibrate", "toggle".
// The angles are drawn up to 6.28 on purpose: a seed keeps its scenario when the number changes.
#[allow(clippy::approx_constant)]
pub(crate) fn events(seed: u64, secs: u32, kinds: &[&str]) -> String {
	let mut rng = Rng(seed * 2654435761 + 99);
	let mut at = 120.0;
	let mut out = String::from("{");
	while at < secs as f64 && !kinds.is_empty() {
		let kind = kinds[(rng.next() * kinds.len() as f64) as usize % kinds.len()];
		let n = (rng.next() * 100.0) as u32;
		let ev = match kind {
			"die" => format!("kind = \"die\", yards = {}, angle = {:.2}", rng.between(300.0, 900.0) as u32, rng.between(0.0, 6.28)),
			"wander" => format!("kind = \"wander\", yards = {}, secs = {}, angle = {:.2}", rng.between(200.0, 900.0) as u32, rng.between(20.0, 180.0) as u32, rng.between(0.0, 6.28)),
			"shift" => format!("kind = \"shift\", yards = {}, angle = {:.2}", rng.between(100.0, 700.0) as u32, rng.between(0.0, 6.28)),
			"afk" => format!("kind = \"afk\", secs = {}", rng.between(30.0, 300.0) as u32),
			"abandon" => format!("kind = \"abandon\", n = {n}"),
			"level" => "kind = \"level\", n = 1".to_string(),
			"zone" => "kind = \"zone\"".to_string(),
			// A look at another step is followed 45 s later by the player's way back to the live step.
			"next" => format!("kind = \"next\" }}, {{ at = {}, kind = \"live\"", at as u32 + 45),
			"prev" => format!("kind = \"prev\" }}, {{ at = {}, kind = \"live\"", at as u32 + 45),
			"recalibrate" => format!("kind = \"recalibrate\", n = {}, gap = 0.1", 1 + n % 25),
			"toggle" => {
				let keys = ["behavior.fastestXp", "behavior.whileHereAim", "behavior.stepReorder", "behavior.skipGrey", "behavior.skipSlow", "behavior.whileHere"];
				let key = keys[(rng.next() * keys.len() as f64) as usize % keys.len()];
				format!("kind = \"set\", key = \"{key}\", value = {}", if rng.next() < 0.5 { "true" } else { "false" })
			}
			other => panic!("unknown event kind {other}"),
		};
		out += &format!("{{ at = {}, {ev} }}, ", at as u32);
		at += rng.between(300.0, 900.0);
	}
	out + "}"
}

/// One scenario played twice, on the same seed: the guide's order (defaults) and Fastest XP.
pub(crate) struct Pair {
	pub d: Value,
	pub f: Value,
}

pub(crate) fn pair(c: &(&'static str, &'static str, &'static str, &'static str, u32, &'static str), seed: u64, secs: u32, kinds: &[&str]) -> Pair {
	let mut s = Scene::new(c.1, c.2, c.3, c.4, c.5);
	s.seconds = secs;
	s.events = events(seed, secs, kinds);
	let d = play(&s);
	let f = play(&s.clone().with(FASTEST));
	Pair { d, f }
}

fn flag(m: &Value) -> String {
	let mut v = Vec::new();
	if !m["stuck"].is_null() {
		v.push(format!("STUCK@{} step {}", m["stuck"]["at"], m["stuck"]["step"]));
	}
	if num(m, "grindXp") > 0.25 * num(m, "xp") {
		v.push(format!("grind {:.0}%", 100.0 * num(m, "grindXp") / num(m, "xp").max(1.0)));
	}
	if num(m, "reversals") > 0.0 {
		v.push(format!("{} reversals", num(m, "reversals")));
	}
	if m["breaks"].as_array().is_some_and(|a| !a.is_empty()) {
		v.push(format!("breaks {}", m["breaks"]));
	}
	v.join(", ")
}

/// The rules every run keeps, in both arms: the player is never stuck, no quest is taken without the quests it needs,
/// no class step is left out for the mode, and the arrow does not flip back and forth.
pub(crate) fn assert_rules(name: &str, m: &Value) {
	assert!(m["stuck"].is_null(), "{name}: stuck {}", m["stuck"]);
	assert!(m["breaks"].as_object().map_or(0, |b| b.len()) + m["breaks"].as_array().map_or(0, |b| b.len()) == 0, "{name}: breaks {}", m["breaks"]);
	assert!(num(m, "reversals") <= 1.0, "{name}: {} reversals", num(m, "reversals"));
	assert!(num(m, "cpuMax") < 0.25, "{name}: one update took {:.0} ms", num(m, "cpuMax") * 1000.0);
}

#[test]
fn a_short_calm_run_keeps_the_rules_and_the_mode_loses_no_xp() {
	// A short run of a new character on a seed: the guide's order against Fastest XP (the whole sweep: `campaign`).
	let c = CHARS.iter().find(|c| c.0 == "orc-warrior-1").unwrap();
	let p = pair(c, 1, 900, &[]);
	assert_rules("defaults", &p.d);
	assert_rules("Fastest XP", &p.f);
	assert!(num(&p.f, "xp") >= 0.9 * num(&p.d, "xp"), "Fastest XP {} xp against {} xp", num(&p.f, "xp"), num(&p.d, "xp"));
	assert_eq!(p.d["classSteps"]["skipped"], p.f["classSteps"]["skipped"]);
}

/// The arrow leads to the camp that finishes the work soonest, not the nearest (Spots.campYards, Core/Engine.lua): two
/// hours of Autopilot in the Barrens and in Ashenvale walk little for small camps (`campWait`, the seconds small camps
/// add over typical ones). Ranked by yards alone, the arrow took 12 Prowler Claws at a camp of 2 spawns (615 s more)
/// and 12 Thistlefur Avengers at a camp of 4 (311 s more): 1,293 and 647 s of camp walk in these runs.
#[test]
fn two_hours_of_autopilot_keep_off_small_camps() {
	for (name, most) in [("orc-shaman-12", 1100.0), ("troll-hunter-22", 500.0)] {
		let c = CHARS.iter().find(|c| c.0 == name).unwrap();
		let mut s = seeded(c, 1, 7200, &[]).with(FASTEST);
		s.stop_level = 0;
		let m = play(&s);
		assert_rules(name, &m);
		assert!(num(&m, "campWait") <= most, "{name}: {:.0} s of walk for small camps, more than {most}", num(&m, "campWait"));
	}
}

/// The kill XP of quest work comes when the work ends: a run whose time ends during the work does not count it
/// (`xpCut`). The guide-order run of the orc warrior ends at 900 s in a block of Vile Familiar kills; the simulator
/// counted that block's XP when the work started, so the short calm run above compared one arm's XP from after its end.
#[test]
fn a_run_that_ends_during_quest_work_does_not_count_that_works_kill_xp() {
	let c = CHARS.iter().find(|c| c.0 == "orc-warrior-1").unwrap();
	let mut s = Scene::new(c.1, c.2, c.3, c.4, c.5);
	s.seconds = 900;
	let d = play(&s);
	assert!(num(&d, "xpCut") > 0.0, "the run ends during work and its kill XP is not counted: {} xp, cut {}", d["xp"], d["xpCut"]);
}

/// A new zone every two minutes and the player's Next and Prev between them, in the first half hour of a new character: in
/// both arms the arrow turns back at most once, nothing sticks and no rule breaks (the player's look is theirs: the arrow
/// player starts the count of reversals over after it). The sweep of `campaign` with SCENARIO_FAMILY=clicks plays the same
/// events over whole runs.
#[test]
fn a_short_run_with_zone_changes_and_step_looks_keeps_the_rules() {
	let c = CHARS.iter().find(|c| c.0 == "orc-warrior-1").unwrap();
	let mut s = Scene::new(c.1, c.2, c.3, c.4, c.5);
	s.seconds = 1800;
	let kinds = ["zone", "next", "zone", "prev", "zone", "zone", "next", "next", "zone", "prev", "zone", "prev"];
	s.events = format!("{{ {} }}", kinds.iter().enumerate().map(|(i, k)| format!("{{ at = {}, kind = \"{k}\" }}", 150 + 120 * i)).collect::<Vec<_>>().join(", "));
	let d = play(&s);
	let f = play(&s.clone().with(FASTEST));
	assert_rules("defaults", &d);
	assert_rules("Fastest XP", &f);
	assert!(num(&d, "stepLooks") >= 5.0 && num(&f, "stepLooks") >= 5.0, "the looks were played: {} and {}", d["stepLooks"], f["stepLooks"]);
	assert!(num(&f, "xp") >= 0.9 * num(&d, "xp"), "Fastest XP {} xp against {} xp", num(&f, "xp"), num(&d, "xp"));
}

/// A step the player looks at (Next) can hold an accept whose prerequisite is handed in on a step still ahead. The giver does
/// not offer it, so the simulated player takes nothing there and the run records no break. The Night elf rogue on seed 2
/// of the `clicks` family (zone, Next and Prev) looked at the Thundris Windweaver step of 02-darkshore at 13,788 s with
/// The Cliffspring River (4762) still in the log, and the sim took The Blackwood Corrupted (4763) anyway. Sim clock
/// changes moved that look (the camp model, the camp-aware work price, the camp weight of the spot pick, then the 0.5.0.1
/// guides), so the test plays seed 30, whose looks meet five such accepts by 20,000 s (2 of seeds 1 to 40 do).
/// A sim clock change can move these looks again: then pick a seed whose run has `notOffered` above 0.
#[test]
fn a_look_at_an_accept_that_is_not_offered_yet_takes_nothing() {
	let c = CHARS.iter().find(|c| c.0 == "nightelf-rogue-1").unwrap();
	let mut s = seeded(c, 30, 300_000, &family_kinds("clicks")).with(FASTEST);
	s.seconds = 20_000;
	s.stop_level = 30;
	let f = play(&s);
	assert!(f["breaks"].as_array().is_none_or(|b| b.is_empty()), "a look made the sim take an accept the giver does not offer: {}", f["breaks"]);
	assert!(num(&f, "notOffered") >= 1.0, "the look at the accept was played: {}", f["notOffered"]);
}

/// One run printed whole, with the stuck state: SCENARIO_ONLY=<name> SCENARIO_FAST=1 for Fastest XP.
#[test]
#[ignore = "probe"]
fn probe_one() {
	let only = std::env::var("SCENARIO_ONLY").unwrap_or_default();
	let seed: u64 = std::env::var("SCENARIO_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
	let secs: u32 = std::env::var("SCENARIO_SECONDS").ok().and_then(|v| v.parse().ok()).unwrap_or(1800);
	let kinds: Vec<&str> = std::env::var("SCENARIO_KINDS").ok().map(|v| v.split(',').filter(|k| !k.is_empty()).map(|k| &*Box::leak(k.to_string().into_boxed_str())).collect()).unwrap_or_default();
	let c = CHARS.iter().find(|c| c.0 == only).expect("SCENARIO_ONLY names a character");
	let mut s = seeded(c, seed, secs, &kinds);
	if let Ok(lua) = std::env::var("SCENARIO_CALL") {
		// SCENARIO_CALL="<seconds>:<Lua body>": run Lua at that second, its prints go to the trace.
		let (at, body) = lua.split_once(':').expect("SCENARIO_CALL is <seconds>:<Lua>");
		let extra = format!("{{ at = {at}, kind = \"call\", fn = function() {body} end }}");
		s.events = if s.events == "{}" { format!("{{ {extra} }}") } else { s.events.replacen('{', &format!("{{ {extra}, "), 1) };
	}
	s.explain = std::env::var("SCENARIO_EXPLAIN").is_ok();
	if std::env::var("SCENARIO_FAST").is_ok() {
		s = s.with(FASTEST);
	}
	// SCENARIO_WITHOUT=<lever group>: the mode with that group at its defaults (as in `campaign`). SCENARIO_LOG=1 keeps
	// every change of the arrow in m.arrowLog.
	if let Ok(group) = std::env::var("SCENARIO_WITHOUT") {
		s = s.with(FASTEST);
		s.lua = super::engine_live_ablation::without(&group);
	}
	if std::env::var("SCENARIO_LOG").is_ok() {
		s.opts.push_str("arrowLog = true,");
	}
	// SCENARIO_OPTS="probePlace = 600,": more options of ARROW.run (tests/lua/arrow_player.lua).
	if let Ok(opts) = std::env::var("SCENARIO_OPTS") {
		s.opts.push_str(&opts);
	}
	let mut m = play(&s);
	if let Ok(path) = std::env::var("SCENARIO_OUT") {
		std::fs::write(path, m.to_string()).unwrap();
	}
	eprintln!("{}", summary(&only, &m));
	let trace = if m["stuck"].is_null() { m["trace"].clone() } else { m["stuck"]["trace"].clone() };
	eprintln!("grind: {}", m["grindWhy"]);
	if let Some(o) = m.as_object_mut() {
		o.remove("trace");
		if let Some(st) = o.get_mut("stuck").and_then(|v| v.as_object_mut()) {
			st.remove("trace");
		}
	}
	if let Some(t) = trace.as_array() {
		for l in t.iter().rev().take(std::env::var("SCENARIO_TRACE").ok().and_then(|v| v.parse().ok()).unwrap_or(25)).rev() {
			eprintln!("  trace: {}", l.as_str().unwrap_or(""));
		}
	}
	eprintln!("{}", serde_json::to_string_pretty(&m).unwrap().chars().take(6000).collect::<String>());
}

/// The mode with each lever group put back to its default, one at a time, for one character.
#[test]
#[ignore = "probe"]
fn probe_ablation() {
	let only = std::env::var("SCENARIO_ONLY").unwrap_or_default();
	let secs: u32 = std::env::var("SCENARIO_SECONDS").ok().and_then(|v| v.parse().ok()).unwrap_or(7200);
	let seed: u64 = std::env::var("SCENARIO_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
	let kinds = family_kinds(&std::env::var("SCENARIO_FAMILY").unwrap_or_else(|_| "calm".into()));
	for c in CHARS.iter().filter(|c| c.0.contains(&only)) {
		let base = {
			let mut s = Scene::new(c.1, c.2, c.3, c.4, c.5);
			s.seconds = secs;
			s.stop_level = target_level(c.4);
			s.events = events(seed, secs, &kinds);
			s
		};
		let mut arms: Vec<(String, Scene)> = vec![("defaults".into(), base.clone()), ("mode".into(), base.clone().with(FASTEST))];
		for group in ["here", "aim", "reorder", "reorderXp", "automation", "skips", "advice", "deathskips", "travel"] {
			let mut s = base.clone();
			s.lua = super::engine_live_ablation::without(group);
			arms.push((format!("mode minus {group}"), s));
		}
		for key in ["behavior.skipGrey", "behavior.skipSlow", "behavior.rareDrops"] {
			let mut s = base.clone();
			s.lua = format!("HopHopQuest.Set(\"behavior.fastestXp\", true); stub.advance(0.6)\nHopHopQuest.Set(\"{key}\", HopHopQuest.GetDefault(\"{key}\")); stub.advance(0.6)\n");
			arms.push((format!("mode minus {}", key.trim_start_matches("behavior.")), s));
		}
		let mut xp = base.clone().with(FASTEST);
		xp.lua = "HopHopQuest.Set(\"behavior.stepReorderXp\", true); stub.advance(0.6)\n".into();
		arms.push(("mode plus XP order".into(), xp));
		// SCENARIO_ARMS=defaults,mode,XP order: only the arms whose name holds one of these words (a name that is one of them, for "mode").
		let want: Vec<String> = std::env::var("SCENARIO_ARMS").map(|v| v.split(',').map(String::from).collect()).unwrap_or_default();
		for (name, s) in arms.into_iter().filter(|(n, _)| want.is_empty() || want.iter().any(|w| n == w || (w != "mode" && n.contains(w.as_str())))) {
			let m = play(&s);
			if let Ok(path) = std::env::var("SCENARIO_OUT") {
				// One JSON line a run, as the campaign writes them, with the arm's name.
				use std::io::Write;
				let mut row = m.clone();
				if let Some(o) = row.as_object_mut() {
					o.remove("trace");
					o.insert("name".into(), c.0.into());
					o.insert("seed".into(), seed.into());
					o.insert("arm".into(), name.clone().into());
				}
				let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
				writeln!(file, "{row}").unwrap();
			}
			eprintln!(
				"{:<18} {:<24} {:>5.0}s lv{} xp {:>7.0} yd {:>6.0} hand-ins {:>3.0} kills {:>4.0} grind {:>5.0} xp  {}",
				c.0,
				name,
				num(&m, "seconds"),
				num(&m, "level"),
				num(&m, "xp"),
				num(&m, "yards"),
				num(&m, "handins"),
				num(&m, "kills"),
				num(&m, "grindXp"),
				flag(&m)
			);
		}
	}
}

/// The kinds of events a family of scenarios draws from.
fn family_kinds(family: &str) -> Vec<&'static str> {
	match family {
		"calm" => vec![],
		"life" => vec!["die", "wander", "afk", "abandon"],
		"levels" => vec!["level", "die"],
		"toggle" => vec!["toggle", "recalibrate"],
		// The player's own clicks and zone changes: a new zone places the guide again, Next and Prev look at a step.
		"clicks" => vec!["zone", "next", "prev", "zone"],
		"chaos" => vec!["die", "wander", "afk", "abandon", "level", "toggle", "recalibrate"],
		other => panic!("unknown family {other}"),
	}
}

/// The level a character plays to: ten for a new one, three more for the others.
fn target_level(level: u32) -> u32 {
	if level == 1 {
		10
	} else {
		level + 3
	}
}

/// One character's scenario on a seed: the events of the family, and for the seeds after the first, a start somewhere
/// else in the zone (seed 1 starts where the guide starts).
pub(crate) fn seeded(c: &(&'static str, &'static str, &'static str, &'static str, u32, &'static str), seed: u64, secs: u32, kinds: &[&str]) -> Scene {
	let mut s = Scene::new(c.1, c.2, c.3, c.4, c.5);
	s.seconds = secs;
	// SCENARIO_LEVEL=60 with a long SCENARIO_SECONDS plays a whole run to that level (the guides hand over to the next).
	s.stop_level = std::env::var("SCENARIO_LEVEL").ok().and_then(|v| v.parse().ok()).unwrap_or_else(|| target_level(c.4));
	let mut ev = events(seed, secs, kinds);
	if seed > 1 {
		let shift = format!("{{ at = 1, kind = \"shift\", yards = {}, angle = {} }}, ", 100 + seed * 130 % 600, seed as f64 * 1.3);
		ev = ev.replacen('{', &format!("{{ {shift}"), 1);
	}
	s.events = ev;
	s
}

/// Every character, `seeds` seeds each, the guide's order against Fastest XP, one JSON line a run in $SCENARIO_OUT.
/// SCENARIO_FAMILY=calm|life|levels|toggle|chaos, SCENARIO_SEEDS=1-3, SCENARIO_ONLY=<part of a name>, SCENARIO_SECONDS,
/// SCENARIO_LEVEL (play to that level), SCENARIO_ARMS=F (one arm), SCENARIO_WITHOUT=<lever group> (the F arm without it),
/// SCENARIO_F_LUA (Lua for the F arm after its settings).
#[test]
#[ignore = "campaign"]
fn campaign() {
	let family = std::env::var("SCENARIO_FAMILY").unwrap_or_else(|_| "calm".into());
	let (lo, hi) = {
		let v = std::env::var("SCENARIO_SEEDS").unwrap_or_else(|_| "1-2".into());
		let (a, b) = v.split_once('-').unwrap_or((&v, &v));
		(a.parse::<u64>().unwrap(), b.parse::<u64>().unwrap())
	};
	let secs: u32 = std::env::var("SCENARIO_SECONDS").ok().and_then(|v| v.parse().ok()).unwrap_or(7200);
	let only = std::env::var("SCENARIO_ONLY").unwrap_or_default();
	let out = std::env::var("SCENARIO_OUT").ok();
	// SCENARIO_ARMS=F (or D): play only that arm; the other one's row is left out.
	let arms = std::env::var("SCENARIO_ARMS").unwrap_or_else(|_| "D,F".into());
	let want = |arm: &str| arms.split(',').any(|a| a.trim() == arm);
	let kinds = family_kinds(&family);
	for c in CHARS.iter().filter(|c| only.is_empty() || c.0.contains(&only)) {
		for seed in lo..=hi {
			let s = seeded(c, seed, secs, &kinds);
			let d = if want("D") { play(&s) } else { serde_json::Value::Null };
			// SCENARIO_WITHOUT=<lever group>: the F arm is the mode with that group at its defaults.
			let mut fs = s.clone().with(FASTEST);
			if let Ok(group) = std::env::var("SCENARIO_WITHOUT") {
				fs.lua = super::engine_live_ablation::without(&group);
			}
			// SCENARIO_F_LUA: Lua run after the F arm's settings (a sweep: HopHopQuest.Set(key, value); stub.advance(0.6)).
			if let Ok(lua) = std::env::var("SCENARIO_F_LUA") {
				fs.lua = format!("{}\n{lua}\n", fs.lua);
			}
			let f = if want("F") { play(&fs) } else { serde_json::Value::Null };
			let (sd, sf) = (num(&d, "seconds"), num(&f, "seconds"));
			eprintln!(
				"{:<18} {family} seed {seed}: D {:>5.0}s lv{} {:>4.0} hand-ins {:>6.0} yd | F {:>5.0}s lv{} {:>4.0} hand-ins {:>6.0} yd | F/D time {:.2} | D: {} | F: {}",
				c.0,
				sd,
				num(&d, "level"),
				num(&d, "handins"),
				num(&d, "yards"),
				sf,
				num(&f, "level"),
				num(&f, "handins"),
				num(&f, "yards"),
				sf / sd.max(1.0),
				flag(&d),
				flag(&f)
			);
			if let Some(path) = &out {
				use std::io::Write;
				let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
				for (arm, m) in [("D", &d), ("F", &f)].into_iter().filter(|(arm, _)| want(arm)) {
					let mut row = m.clone();
					if let Some(o) = row.as_object_mut() {
						o.remove("trace");
						o.insert("name".into(), c.0.into());
						o.insert("family".into(), family.clone().into());
						o.insert("seed".into(), seed.into());
						o.insert("arm".into(), arm.into());
						o.insert("target".into(), s.stop_level.into());
					}
					writeln!(file, "{row}").unwrap();
				}
			}
		}
	}
}
