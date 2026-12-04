//! The routing benchmark (docs/BENCH.md): a fixed set of scenarios that every build plays the same way, so two builds
//! compare on one ruler. The set holds fresh starts to level 10, starts in deep guides, and returning characters
//! (engine-returning.rs) from saved snapshots, each on three seeds and in three modes:
//!
//! - D: the guide's order.
//! - F: Fastest XP.
//! - L: Fastest XP with Live order (fork.liveOrder).
//! - O: every fork switch off, as upstream acts. On a tree whose addon is upstream's, D and F are upstream's own modes
//!   (tools/bench.js scorecard plays them there).
//!
//! `bench` writes one JSON line a run in $BENCH_OUT. Play it with `tools/bench.js run`, which sets the variables:
//! BENCH_SEEDS=1-3, BENCH_ARMS=D,F,L, BENCH_KINDS=fresh,mid,returning, BENCH_ONLY=<part of a name>, BENCH_JOBS=<threads>,
//! BENCH_LUA=<Lua run after each arm's settings: a what-if>, BENCH_TRACE=1 (keeps the arrow log of every run) and
//! SCENARIO_SNAPS=<the folder of the returning snapshots> (tests/fixtures/bench/snaps).

use super::engine_returning::{scene as returning_scene, scene_of, snapshot, Char, Open, Place, STARTS};
use super::engine_scenarios::{play, seeded, Scene, CHARS, FASTEST};
use serde_json::{json, Value};
use std::sync::Mutex;

/// The fresh starts of CHARS (level 1) play to level 10.
const FRESH: &str = "fresh";
/// Starts in deep guides, by CHARS name. A level takes hours there, so they play SECONDS and are judged by their XP.
const MID: &[&str] = &["orc-shaman-12", "troll-hunter-22", "undead-warlock-33", "orc-rogue-52"];
/// Returning characters, by STARTS name: RETURNING_LEVELS levels on from where they come back.
const RETURNING: &[&str] = &["gnome-warlock-34", "undead-mage-34", "tauren-druid-21", "orc-warrior-30"];
/// The levels a returning character plays (engine-returning.rs plays 5; the bench keeps its time down).
const RETURNING_LEVELS: u32 = 3;
/// The clock limit of a fresh or deep start. A run that does not reach its level by then is marked `reached: false`.
const SECONDS: u32 = 7200;
const LIVE: &[(&str, &str)] = &[("behavior.fastestXp", "true"), ("fork.liveOrder", "true")];

/// One scenario of the set on one seed: its name, kind, the scene to play and the seconds of its own run (0 if unknown).
struct Case {
	name: &'static str,
	kind: &'static str,
	seed: u64,
	scene: Scene,
	reference: f64,
}

fn seeds() -> (u64, u64) {
	let v = std::env::var("BENCH_SEEDS").unwrap_or_else(|_| "1-3".into());
	let (a, b) = v.split_once('-').unwrap_or((&v, &v));
	(a.parse().expect("BENCH_SEEDS is a number or a range"), b.parse().expect("BENCH_SEEDS is a number or a range"))
}

/// Whether `name` is one of the comma separated names in `list` (an empty list wants everything).
fn wanted(list: &str, name: &str) -> bool {
	let names: Vec<&str> = list.split(',').map(str::trim).filter(|n| !n.is_empty()).collect();
	names.is_empty() || names.contains(&name)
}

const RACES: &[(&str, &str)] =
	&[("Human", "Alliance"), ("Dwarf", "Alliance"), ("Gnome", "Alliance"), ("NightElf", "Alliance"), ("Orc", "Horde"), ("Undead", "Horde"), ("Tauren", "Horde"), ("Troll", "Horde")];
const CLASSES: &[&str] = &["WARRIOR", "PALADIN", "HUNTER", "ROGUE", "PRIEST", "SHAMAN", "MAGE", "WARLOCK", "DRUID"];

/// The character of a replay file: a start that tools/replay-report.js built from a pasted routing report.
/// BENCH_REPLAY names the JSON file: { name, race, class, level, open ("own" or "login"), snap }. The start is the
/// character as the report found it, so there is one start and no seed makes a mess: it plays seed 0.
fn replay_case(path: &str) -> Case {
	let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("BENCH_REPLAY {path}: {e}"));
	let v: Value = serde_json::from_str(&text).expect("a replay file is JSON");
	let text_of = |k: &str| v[k].as_str().unwrap_or_else(|| panic!("the replay file has no {k}"));
	let (race, faction) = RACES.iter().find(|r| r.0 == text_of("race")).unwrap_or_else(|| panic!("no race {}", text_of("race")));
	let class = CLASSES.iter().find(|c| **c == text_of("class")).unwrap_or_else(|| panic!("no class {}", text_of("class")));
	let level = v["level"].as_u64().expect("the replay file has a level") as u32;
	let name: &'static str = Box::leak(text_of("name").to_string().into_boxed_str());
	let start = (name, name, level);
	let c: &'static Char = Box::leak(Box::new((name, *faction, *race, *class, level, "")));
	let open = if v["open"].as_str() == Some("login") { Open::Login } else { Open::Own };
	let (mut scene, _, _) = scene_of(c, &start, &v["snap"], 0, Place::Left, open);
	scene.stop_level = level + RETURNING_LEVELS;
	Case { name, kind: "replay", seed: 0, scene, reference: 0.0 }
}

/// The cases of the set that BENCH_KINDS, BENCH_ONLY and BENCH_SEEDS ask for, in a fixed order. With BENCH_REPLAY
/// set, the one start of that replay file.
fn cases() -> Vec<Case> {
	if let Ok(path) = std::env::var("BENCH_REPLAY") {
		return vec![replay_case(&path)];
	}
	let kinds = std::env::var("BENCH_KINDS").unwrap_or_else(|_| "fresh,mid,returning".into());
	let only = std::env::var("BENCH_ONLY").unwrap_or_default();
	let (lo, hi) = seeds();
	let mut out = Vec::new();
	for c in CHARS.iter() {
		let kind = if c.4 == 1 {
			FRESH
		} else if MID.contains(&c.0) {
			"mid"
		} else {
			continue;
		};
		if wanted(&kinds, kind) && wanted(&only, c.0) {
			for seed in lo..=hi {
				let mut scene = seeded(c, seed, SECONDS, &[]);
				if kind == "mid" {
					scene.stop_level = 0;
				}
				out.push(Case { name: c.0, kind, seed, scene, reference: 0.0 });
			}
		}
	}
	for name in RETURNING {
		let start = STARTS.iter().find(|s| s.0 == *name).unwrap_or_else(|| panic!("no start {name}"));
		if wanted(&kinds, "returning") && wanted(&only, name) {
			assert!(std::env::var("SCENARIO_SNAPS").is_ok(), "set SCENARIO_SNAPS to tests/fixtures/bench/snaps: a returning start plays from its saved snapshot");
			let snapshot = snapshot(start);
			for seed in lo..=hi {
				let (mut scene, _, _) = returning_scene(start, &snapshot["snap"], seed, Place::City, Open::Login);
				scene.stop_level = start.2 + RETURNING_LEVELS;
				out.push(Case { name, kind: "returning", seed, scene, reference: 0.0 });
			}
		}
	}
	out
}

/// Every switch of the fork's My features page off, as upstream acts (Core/ForkFlags.lua AllOff). The switches that have no
/// setting of their own are also in the saved settings, so they are off before the login places the character (and the guide
/// order, which reads its switch as the guide is read in). The ones with a setting of their own are off by default or follow
/// AllOff. A tree without the switches (upstream) has no Fork.
const ALL_OFF: &str = "if Polestar.Fork then Polestar.Fork.AllOff(); stub.advance(0.6) end";

const ALL_OFF_BEFORE_LOGIN: &str = "if Polestar.Fork then Polestar.Fork.AllOff() end";

/// `fork.<id>` = false for each switch of ForkFlags.lua that is a setting of its own `fork.<id>` (the spec names no `key`).
fn all_off_settings() -> &'static [(&'static str, &'static str)] {
	static OFF: std::sync::OnceLock<Vec<(&'static str, &'static str)>> = std::sync::OnceLock::new();
	OFF.get_or_init(|| {
		let text = std::fs::read_to_string(forge_addontest::run::addons_dir().join("Polestar/Core/ForkFlags.lua")).unwrap_or_default();
		text.lines()
			.filter(|l| l.starts_with("Fork.Add({ id = \"") && !l.contains(" key = "))
			.filter_map(|l| l.split('"').nth(1))
			.map(|id| (&*Box::leak(format!("fork.{id}").into_boxed_str()), "false"))
			.collect()
	})
}

/// The settings and the Lua of a mode.
fn mode(arm: &str) -> (&'static [(&'static str, &'static str)], &'static str) {
	match arm {
		"D" => (&[], ""),
		"F" => (FASTEST, ""),
		"L" => (LIVE, ""),
		"O" => (all_off_settings(), ALL_OFF),
		other => panic!("unknown arm {other}: D, F, L or O"),
	}
}

fn num(v: &Value, k: &str) -> f64 {
	v[k].as_f64().unwrap_or(0.0)
}

/// The run's metrics as the bench keeps them: plain numbers, no names, nothing that depends on the machine except
/// `cpuMax` and `mem`, which the compare reads but never judges.
fn row(case: &Case, arm: &str, m: &Value, trace: bool) -> Value {
	let breaks: Vec<Value> = m["breaks"].as_array().cloned().unwrap_or_default();
	let mut out = json!({
		"name": case.name, "kind": case.kind, "seed": case.seed, "arm": arm,
		"target": case.scene.stop_level, "reached": m["reachedLevel"].as_bool().unwrap_or(false), "ref": case.reference,
		"seconds": num(m, "seconds"), "level": m["level"], "xp": num(m, "xp"), "xpPerMin": num(m, "xpPerMin"),
		"yards": num(m, "yards"), "handins": num(m, "handins"), "kills": num(m, "kills"),
		"back": num(m, "back"), "backLegs": num(m, "backLegs"), "legs": num(m, "legs"), "passes": num(m, "passes"), "passedNever": num(m, "passedNever"),
		"reversals": num(m, "reversals"), "stuck": !m["stuck"].is_null(), "breaks": breaks.len(),
		"cpuMax": num(m, "cpuMax"), "mem": num(m, "mem"),
		"returnCheck": m["returnCheck"], "guide0": m["guide0"], "step0": m["step0"], "arrow0": m["arrow0"], "levelAt": m["levelAt"], "buckets": m["buckets"],
	});
	if let Some(at) = m["stuck"].get("at") {
		out["stuckAt"] = at.clone();
	}
	if !breaks.is_empty() {
		out["breakList"] = json!(breaks.iter().take(3).collect::<Vec<_>>());
	}
	if trace {
		out["arrowLog"] = m["arrowLog"].clone();
		out["arrowLogCapped"] = m["arrowLogCapped"].clone();
	}
	out
}

/// Plays one case in one mode. BENCH_LUA runs after the mode's settings (a what-if).
fn run(case: &Case, arm: &str, lua: &str, trace: bool) -> Value {
	let (settings, arm_lua) = mode(arm);
	let mut s = case.scene.clone().with(settings);
	// A returning character plays on a first install, which has no saved settings (engine-scenarios.rs `first_install`), so
	// the saved switches above reach nothing. Its switches go off before the login, as a player's saved ones are.
	if arm == "O" && s.returning {
		s.world = format!("{}\n{ALL_OFF_BEFORE_LOGIN}\n", s.world);
	}
	s.lua = format!("{}\n{arm_lua}\n{lua}\n", s.lua);
	if trace {
		s.opts = format!("{} arrowLog = true,", s.opts);
	}
	row(case, arm, &play(&s), trace)
}

/// The set, every mode, one JSON line a run in $BENCH_OUT (the order is fixed: case, seed, mode).
#[test]
#[ignore = "campaign"]
fn bench() {
	let arms: Vec<String> = std::env::var("BENCH_ARMS").unwrap_or_else(|_| "D,F,L".into()).split(',').map(|a| a.trim().to_string()).filter(|a| !a.is_empty()).collect();
	let lua = std::env::var("BENCH_LUA").unwrap_or_default();
	let trace = std::env::var("BENCH_TRACE").is_ok_and(|v| v == "1");
	let jobs = std::env::var("BENCH_JOBS").ok().and_then(|v| v.parse().ok()).unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get()).min(4));
	let cases = cases();
	assert!(!cases.is_empty() && !arms.is_empty(), "the bench plays no run: check BENCH_ONLY, BENCH_KINDS, BENCH_SEEDS and BENCH_ARMS");
	let work: Vec<(usize, &Case, &str)> = cases.iter().flat_map(|c| arms.iter().map(move |a| (c, a.as_str()))).enumerate().map(|(i, (c, a))| (i, c, a)).collect();
	let next = Mutex::new(0usize);
	let done: Mutex<Vec<(usize, Value)>> = Mutex::new(Vec::new());
	std::thread::scope(|scope| {
		for _ in 0..jobs {
			scope.spawn(|| loop {
				let i = {
					let mut n = next.lock().unwrap();
					let i = *n;
					*n += 1;
					i
				};
				let Some((idx, case, arm)) = work.get(i) else { break };
				let r = run(case, arm, &lua, trace);
				eprintln!(
					"{:<18} {:<9} seed {} {arm}: {:>6.0}s to level {} ({}), {:>6.0} yd, back {:>4.0}s, {} reversals{}",
					case.name,
					case.kind,
					case.seed,
					num(&r, "seconds"),
					r["level"],
					if r["reached"] == true { "reached" } else { "CAP" },
					num(&r, "yards"),
					num(&r, "back"),
					num(&r, "reversals"),
					if r["stuck"] == true { ", STUCK" } else { "" }
				);
				done.lock().unwrap().push((*idx, r));
			});
		}
	});
	let mut rows = done.into_inner().unwrap();
	rows.sort_by_key(|(i, _)| *i);
	if let Ok(path) = std::env::var("BENCH_OUT") {
		let text: String = rows.iter().map(|(_, r)| format!("{r}\n")).collect();
		std::fs::write(path, text).unwrap();
	}
}

/// The bench's yardstick is only as good as its repeats: one scenario played twice gives the same run, apart from the
/// CPU and memory of the machine. A row has every field the compare reads, and the modes differ in what they set.
#[test]
fn a_bench_run_repeats_and_has_its_fields() {
	let c = CHARS.iter().find(|c| c.0 == "orc-warrior-1").unwrap();
	let case = Case { name: c.0, kind: FRESH, seed: 1, scene: seeded(c, 1, 900, &[]), reference: 0.0 };
	let (a, b) = (run(&case, "D", "", true), run(&case, "D", "", true));
	let strip = |mut r: Value| {
		for k in ["cpuMax", "mem"] {
			r.as_object_mut().unwrap().remove(k);
		}
		r
	};
	assert_eq!(strip(a.clone()), strip(b), "a second run of one scenario differs");
	for k in ["name", "kind", "seed", "arm", "target", "reached", "seconds", "level", "xp", "yards", "back", "reversals", "stuck", "breaks", "levelAt", "buckets", "arrowLog"] {
		assert!(!a[k].is_null(), "the row has no {k}");
	}
	let log = a["arrowLog"].as_array().unwrap();
	assert!(!log.is_empty() && log[0]["key"].is_string() && log[0]["t"].is_number(), "the arrow log has no entries");
	// The trace only reads: a run with the arrow log plays as one without it.
	let plain = run(&case, "D", "", false);
	assert!(plain["arrowLog"].is_null());
	let mut traced = strip(a.clone());
	for k in ["arrowLog", "arrowLogCapped"] {
		traced.as_object_mut().unwrap().remove(k);
	}
	assert_eq!(strip(plain), traced, "the arrow log changes the run");
	assert!(all_off_settings().len() >= 15 && all_off_settings().iter().any(|s| s.0 == "fork.guideOrder"), "the switches are read from ForkFlags.lua: {:?}", all_off_settings());
	let live = run(&case, "L", "", false);
	assert_eq!(live["arm"], "L");
	assert!(live["arrowLog"].is_null(), "the arrow log is kept only with BENCH_TRACE");
}

/// A replay file (tools/replay-report.js) makes one case of kind "replay": the character of the file, three levels on.
#[test]
fn a_replay_file_makes_one_case_for_its_character() {
	let file = std::env::temp_dir().join(format!("bench-replay-{}.json", std::process::id()));
	let snap = json!({ "xp": 100, "xpMax": 900, "map": 1424, "x": 51.2, "y": 58.8, "done": [1, 2], "log": [], "items": [], "known": [], "recent": [], "guide": "forever/alliance/30-40/01-hillsbrad-foothills" });
	std::fs::write(&file, json!({ "name": "replay-gnome-warlock-34", "race": "Gnome", "class": "WARLOCK", "level": 34, "open": "own", "snap": snap }).to_string()).unwrap();
	let case = replay_case(file.to_str().unwrap());
	std::fs::remove_file(&file).ok();
	assert_eq!((case.name, case.kind, case.seed), ("replay-gnome-warlock-34", "replay", 0));
	assert_eq!((case.scene.race, case.scene.class, case.scene.faction, case.scene.stop_level), ("Gnome", "WARLOCK", "Alliance", 34 + RETURNING_LEVELS));
	assert!(case.scene.world.contains("w.completed[q] = true") && case.scene.world.contains("1424"), "the world sets the place and the finished quests");
}
