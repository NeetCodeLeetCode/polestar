//! The settings window over a session of real use stays quick and keeps nothing it does not need: the whole
//! addon on the stubbed world, a guide open and its window shown, ROUNDS rounds of what a player does in it
//! (settings-session.lua): open it, every page and tab (each scrolled down and up), a search typed and cleared
//! twice, on five tabs two of each kind of control (a switch flipped and back, a dropdown opened and a choice
//! picked and put back, a slider dragged and let go, a colour picked on the wheel and the picker closed), a key
//! binding captured and cancelled, Reset page and its Undo, a profile switched and back, the window closed, the
//! Install pages one after another, the route choice window opened and closed.
//!
//! Per action, rounds 2 and on (the first builds what each page needs once): addon ms (the action's calls with
//! every handler they run, and the handlers of the frame after it, less an idle frame's) and the addon's KiB (a
//! run with tests/lua/stub_alloc.lua, apart, its wrappers would slow every call). The milliseconds are read off the
//! profiler's instruction clock (tests/lua/profile.lua: `start({ instructions = true })`): the Lua VM instructions
//! the addon runs, at the rate that makes the reference handler cost 6.95 ms. They are the same on every run and
//! every machine, so a budget fails for a change in the addon and for nothing else; the wall clock they replaced
//! passed and failed between identical runs on a busy machine (27 ms against a 13 ms budget). After each round, the heap after two full collects: the third round keeps no
//! more than the second (KEPT_SLACK: measured +21 KiB, +325 the second over the first), and makes no frame or
//! font string and at most 8 textures (measured 5; frames, pages and rows are all reused).
//!
//! Each budget is the figure of a run on 2026-12-02 (next 7beee85f, the lua5.1 interpreter) and 30 percent (ms)
//! or a fifth (KiB): lower a budget when a change lowers the figure, never raise one to make a change pass. The
//! figures below are those of the run of 2026-11-15 on the wall clock (fix/settings-hover-040); an instruction
//! counts about 2.5 times what the wall clock read for the addon's own work, as a C call (string.format,
//! table.sort) costs the reference more than it costs the addon. Before that branch (release/040-data 36bb3028ac, the same session with every control of the
//! tabs): Reset page 3,945 ms and 19.7 MB (it wrote every setting of the page, each refreshing the window and
//! the look on its own), a search keystroke 18.2 ms, its worst 149 ms (each preset card's summary listed every
//! control of every page for each of its settings). Before its second round (561748c7fa): a switch 24.6 ms, a
//! dropdown's pick 23.2, a slider's release 31.7 (a look setting repainted and walked every frame, region and
//! row of every page built; every click re-checked every page's settings for the sidebar's dots), Reset page
//! 99.5 and its Undo 93, a profile switch 99.9 (every row of every page refreshed), the colour picker closed
//! after Cancel 71 (the settle refreshed the look a second time for the same value), a search keystroke 377 KiB.

use forge_addontest::{emitted, Addon, RunAddon};
use serde_json::Value;

const ROUNDS: u32 = 3;
const PER_KIND: u32 = 2;
const KEPT_SLACK: f64 = 64.0;
// The least a time budget is, for an action that costs next to nothing (a close, a scroll, a cancel). The instruction
// clock counts in steps of 0.0385 ms and an action of a few steps moves by one between runs of the same build:
// "colour close" read 0.17 and 0.21 ms in one run here, 0.21 and 0.214 ms on CI, against the 0.2 this floor was.
// 0.3 is eight steps: past that noise, and a long way under what a real slowdown of one of these costs.
const FLOOR_MS: f64 = 0.3;
// (action, median ms, median KiB): the run's median and 30 percent (ms; FLOOR_MS at least) or a fifth (KiB; 2 at
// least). Measured on the wall clock (2026-11-15): open 8.4 ms / 92.6 KiB, a tab 4.4 / 48.8, a search keystroke 12.4 / 130, a switch
// 4.0 / 31, a dropdown's pick 3.9 / 19, a slider's step 1.7 / 1.2 and its release 4.2 / 36, the colour wheel
// 10.8 / 1.5 a move and 0.14 / 1.1 closed after Cancel, Reset page with three settings off 24.6 / 588 and its
// Undo 25.4 / 553, a profile switch 29.0 / 556, an Install page 3.5 / 72.6.
const BUDGETS: &[(&str, f64, f64)] = &[
	// 17.7 ms after the 0.5.0.1 merge (25.4 before: upstream's settings rework builds less on open): 23.0.
	("open", 23.0, 112.0),
	("close", FLOOR_MS, 2.0),
	("select", 16.3, 59.0),
	("scroll", FLOOR_MS, 2.0),
	// 36.7 ms on next before the 0.5.0.1 merge; 47.8 after it. Upstream's settings rework (search match spans, grouped
	// search, Options.lua renderSearch and layoutSections) costs it, with no change in the fork's code. Its search
	// clear went from 14.0 to 7.7 ms, and opening the window and a first page got faster too: 50.0 and 10.0.
	("search type", 50.0, 156.0),
	("search clear", 10.0, 102.0),
	("toggle", 9.7, 37.0),
	// 0.37 ms on next before the 0.5.0.1 merge; 0.78 after it (upstream's reworked dropdown menu): 1.0.
	("dropdown open", 1.0, 3.2),
	// 23 KiB until Grid size went from Guide to Look > Guide window (the pages ordered by the player's journey): the
	// session's one dropdown is now Trackers' flight time format, 33.4 KiB a pick (as it was before), and a fifth.
	("dropdown pick", 10.1, 40.0),
	// 2.0 KiB measured after the 0.4.5 merge (the pages it adds): 2.5.
	("slider step", 4.6, 2.5),
	// 44 KiB on next. The fork's "My features" page (20 more rows the release walks) took it to 44.5 KiB: 46.
	("slider release", 10.8, 46.0),
	("colour open", FLOOR_MS, 2.2),
	("colour drag", 22.6, 2.0),
	("colour close", FLOOR_MS, 2.0),
	("keybind capture", FLOOR_MS, 2.0),
	("keybind cancel", FLOOR_MS, 2.0),
	("reset page", 96.5, 706.0),
	("undo", 93.5, 664.0),
	("profile switch", 92.1, 667.0),
	// 86.3 KiB on next before the 0.5.0.1 merge; 88.0 after it (upstream's Install pages): 90. Most other actions
	// allocate less after it (open 97 to 28 KiB, a profile switch 607 to 475).
	("install page", 15.2, 90.0),
	("install close", FLOOR_MS, 2.0),
	("path open", 2.4, 16.0),
	("path close", FLOOR_MS, 2.0),
];

const SCRIPT: &str = include_str!("settings-session.lua");

fn run(alloc: bool) -> Value {
	let mut stubs = vec!["stub_world.lua", "profile.lua"];
	if alloc {
		stubs.push("stub_alloc.lua");
	}
	emitted(&RunAddon {
		stubs,
		addons: vec![Addon::name("HopHopQuest")],
		login: true,
		before: "stub.profile.start({ instructions = true })".into(),
		script: SCRIPT.replace("ROUNDS", &ROUNDS.to_string()).replace("PER_KIND", &PER_KIND.to_string()),
		..Default::default()
	})
	.remove(0)
}

fn num(v: &Value) -> f64 {
	v.as_f64().unwrap_or(f64::NAN)
}

#[test]
fn settings_session_action_timing() {
	let time = run(false);
	let report = format!("measured {time}");
	// An empty Lua list reaches JSON as [] or {}.
	let errors = &time["errors"];
	let none = errors.as_array().is_some_and(|a| a.is_empty()) || errors.as_object().is_some_and(|o| o.is_empty());
	assert!(none, "every action ran: {errors}");
	for (action, ms, _) in BUDGETS {
		let m = num(&time["actions"][action]["median"]);
		assert!(m <= *ms, "{action}: {m:.3} ms (budget {ms}): {report}");
	}
	println!("{report}");
}

#[test]
fn settings_session_action_allocations_and_round_growth() {
	let alloc = run(true);
	let report = format!("allocated {alloc}");
	for (action, _, kib) in BUDGETS {
		let k = num(&alloc["actions"][action]["median"]);
		assert!(k <= *kib, "{action}: {k:.1} KiB (budget {kib}): {report}");
	}
	let r = &alloc["rounds"];
	let n = ROUNDS as usize;
	let growth = num(&r[n - 1]["kept"]) - num(&r[n - 2]["kept"]);
	assert!(growth <= KEPT_SLACK, "round {n} kept {growth:.0} KiB over the one before (slack {KEPT_SLACK}): {report}");
	assert_eq!((r[n - 1]["frames"].as_u64(), r[n - 1]["strings"].as_u64()), (Some(0), Some(0)), "round {n} made frames or strings: {report}");
	assert!(num(&r[n - 1]["textures"]) <= 8.0, "round {n} made textures: {report}");
	println!("{report}");
}
