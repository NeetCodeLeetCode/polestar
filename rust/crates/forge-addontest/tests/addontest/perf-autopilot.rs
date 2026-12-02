//! Autopilot's cost (behavior.fastestXp, Core/FastestXP.lua): the setup page's first mode turns on the planners
//! that poll every 0.5 s (the step reorder, Core/StepOrder.lua; the arrow that takes nearby objectives and the
//! "While you're here" lines). tests/perf.test.js measures the default settings, where these planners are off.
//! Here a character with eight open quests around it plays a synthetic guide with Autopilot on:
//!
//!   - standing still for IDLE seconds (a vendor, the mail, a talk): the addon's time a second, its allocations a
//!     second and its worst frame;
//!   - walking for WALK seconds at 7 yards a second through the quests' camps: the same three figures.
//!
//! Each figure is the fastest of ROUNDS rounds. The allocations (the collector stopped) fail CI where they are over
//! their budget; the milliseconds are timing budgets (assert_timing!: they warn on GitHub's shared runners and fail
//! on a quiet machine), scaled as settings-perf.rs scales its budgets (the reference handler's timing against
//! REF_BASELINE). The test also checks that both planners polled in each window, so it never passes with Autopilot
//! doing nothing.
//!
//! Elwynn here is 3000 yd across (30 yd per map percent on x) and 2000 yd high (20 yd per percent on y).

use forge_addontest::{assert_timing, emitted, Addon, RunAddon, TEST_PACK, TEST_SOURCE};
use serde_json::Value;

const ROUNDS: u32 = 3;
const IDLE: u32 = 10;
const WALK: u32 = 10;
/// Addon milliseconds a second, standing still and walking, with Autopilot on. Measured on next 7beee85f (2026-12-02,
/// reference 6 to 9 ms): standing still 0.25, walking 4.05 to 4.12 before the step order search read its tables in
/// place (Core/StepOrder.lua solve), 2.3 to 3.2 after; Autopilot off 0.17 and 0.15. The search runs at each poll the
/// player has moved since, so walking pays for it twice a second.
const IDLE_MS: f64 = 1.0;
const WALK_MS: f64 = 4.0;
/// The worst single frame (0.05 s) in either window: the routing report calls a poll over 4 ms slow
/// (UI/RoutingReportCost.lua).
const FRAME_MS: f64 = 4.0;
/// KiB allocated a second, standing still and walking. Autopilot off allocates 6 to 8 of these (the stub world and the
/// clock); the rest is the planners' own, mostly the Course log's numbers, rebuilt every 2 s (Course.DETAIL_SECS).
const IDLE_KIB: f64 = 20.0;
const WALK_KIB: f64 = 24.0;
const REF_BASELINE: f64 = 6.95;
const CPU_CLOCK: bool = !cfg!(windows);

const WORLD: &str = r#"
local w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.level = 5
w.zone, w.subzone = "Elwynn Forest", ""
w.moveTo(1429, 47.6, 45.1)
for q = 101, 108 do w.onQuest(q, { { required = 8, fulfilled = 0 } }, "Quest " .. q) end
"#;

/// The camps of quests 101 to 108: four within 180 yards of the player (the "While you're here" radius Autopilot
/// writes), four farther out.
const CAMPS: [(f64, f64); 8] = [(44.0, 47.0), (51.0, 44.0), (49.0, 50.0), (45.0, 41.0), (40.0, 55.0), (56.0, 52.0), (47.0, 62.0), (39.0, 36.0)];

fn guide() -> String {
	let mut steps = String::new();
	for (i, (x, y)) in CAMPS.iter().enumerate() {
		let q = 101 + i;
		steps += &format!(r#"{{ title = "Camp {q}", goals = {{ {{ t = "kill", target = "Mob {q}", npc = {npc}, count = 8, quest = {q}, oi = 1, map = 1429, x = {x}, y = {y} }} }} }},"#, npc = 900 + i);
	}
	for i in 0..CAMPS.len() {
		let q = 101 + i;
		steps += &format!(r#"{{ title = "Hand in {q}", goals = {{ {{ t = "turnin", quest = {q}, title = "Quest {q}", npc = 800, npcName = "Marshal", map = 1429, x = 48.0, y = 42.0 }} }} }},"#);
	}
	steps += r#"{ title = "Wait", goals = { { t = "level", level = 10 } } },"#;
	format!(r#"Polestar.RegisterGuide({{ id = "test/autopilot", pack = "test", title = "Autopilot", minLevel = 1, maxLevel = 10, steps = {{ {steps} }} }})"#)
}

const MEASURE: &str = r#"
local P, gc, w = stub.profile, collectgarbage, stub.world
function flush() stub.advance(0.6) end
local out = { rounds = {} }
local c0, c1 = os.clock(), os.clock()
while c1 == c0 do c1 = os.clock() end
out.resolution = math.min((c1 - c0) * 1000, 1)
local refFrame = CreateFrame("Frame")
refFrame:RegisterEvent("POLESTAR_TEST_REFERENCE")
local refText = { "Kobold Vermin slain: 3/10", "Gold Dust: 1/5", "Tough Wolf Meat: 4/8", "Plainstrider Beak: 0/7",
	"Bring the meat to Grull Hawkwind", "Speak with Thrall in Orgrimmar", "Zhevra Hooves: 2/4", "Explore the Crossroads" }
refFrame:SetScript("OnEvent", function(_, _, i)
	local rows = {}
	for k = 1, #refText do
		local text = refText[k]
		local name, have, need = text:match("^(.-): (%d+)/(%d+)$")
		rows[k] = { name = name or text, done = have ~= nil and tonumber(have) >= tonumber(need), key = (text:lower():gsub("%W", "")) }
	end
	table.sort(rows, function(a, b) return a.key < b.key end)
	local dx, dy = i % 100 - 50, i % 37 - 18
	return string.format("%s (%s) %.1f yd", rows[1].name, rows[1].done and "done" or "open", math.sqrt(dx * dx + dy * dy))
end)
out.reference = math.huge

Polestar.Set("behavior.fastestXp", AUTOPILOT)
flush(); flush()
out.reorder, out.aim = Polestar.Get("behavior.stepReorder"), Polestar.Get("behavior.whileHereAim")
P.start()

-- The planners' polls in the report's "Planner cost" rows (Core/Course/Stats.lua).
local function polls()
	local n = {}
	for _, r in ipairs(Polestar.Course.Stats.Rows()) do n[r.name] = r.n end
	return n
end

-- Frames of 0.05 s for `seconds`, with move(i) before each: the addon's ms and KiB a second and its worst frame,
-- and the planners' polls in the window.
local function window(seconds, move)
	gc("collect"); gc("stop")
	local k0, t0, worst, p0 = gc("count"), P.total(), 0, polls()
	for i = 1, seconds * 20 do
		if move then move(i) end
		local f = P.total()
		stub.advance(0.05)
		local d = P.total() - f
		if d > worst then worst = d end
	end
	local r = { ms = (P.total() - t0) / seconds, kib = (gc("count") - k0) / seconds, worst = worst }
	gc("restart")
	local p1 = polls()
	r.reorder = (p1["reorder poll"] or 0) - (p0["reorder poll"] or 0)
	r.here = (p1["While-here poll"] or 0) - (p0["While-here poll"] or 0)
	return r
end

-- 7 yards a second (0.35 yd a frame) south from the start through the camps at 49, 50 and 47, 62, and back.
local x0, y0 = w.x, w.y
local function walk(i)
	local frames = WALK * 20
	local leg = i <= frames / 2 and i or frames - i
	w.moveTo(1429, x0, y0 + leg * 0.35 / 20)
end

for r = 1, ROUNDS do
	gc("collect")
	local t = P.total()
	for i = 1, 5000 do stub.fire("POLESTAR_TEST_REFERENCE", i) end
	out.reference = math.min(out.reference, (P.total() - t) / 10)
	w.moveTo(1429, x0, y0)
	flush()
	out.rounds[r] = { idle = window(IDLE), walk = window(WALK, walk) }
end
emit(out)
"#;

fn measure(autopilot: bool) -> Value {
	let script = MEASURE.replace("AUTOPILOT", if autopilot { "true" } else { "false" }).replace("ROUNDS", &ROUNDS.to_string()).replace("IDLE", &IDLE.to_string()).replace("WALK", &WALK.to_string());
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua", "profile.lua"],
		before: WORLD.into(),
		addons: vec![Addon::files("Polestar", &["Core/Core.xml"])],
		saved: vec![("Polestar".into(), r#"PolestarCharDB = { schema = 1, guide = "test/autopilot" }"#.into())],
		script: [TEST_PACK, TEST_SOURCE, &guide(), "stub.login()", r#"stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)"#, &script].join("\n"),
		..Default::default()
	})
	.remove(0)
}

fn num(v: &Value) -> f64 {
	v.as_f64().unwrap_or(f64::NAN)
}

/// The fastest of the rounds for figure `k` of window `w` ("idle" or "walk").
fn fastest(out: &Value, w: &str, k: &str) -> f64 {
	out["rounds"].as_array().unwrap().iter().map(|r| num(&r[w][k])).fold(f64::INFINITY, f64::min)
}

#[test]
fn autopilot_standing_still_and_walking_stays_within_its_budgets() {
	let out = measure(true);
	let off = measure(false);
	let report = format!("Autopilot on: {out}; Autopilot off: {off}");
	assert_eq!(out["reorder"], true, "Autopilot turns the step reorder on: {report}");
	assert_eq!(out["aim"], true, "Autopilot turns the arrow that takes nearby objectives on: {report}");
	for r in out["rounds"].as_array().unwrap() {
		for w in ["idle", "walk"] {
			assert!(num(&r[w]["reorder"]) >= 10.0, "the step reorder polled in the {w} window: {report}");
			assert!(num(&r[w]["here"]) >= 10.0, "the arrow's planner polled in the {w} window: {report}");
		}
	}
	let scale = (num(&out["reference"]) / REF_BASELINE).max(1.0);
	let slack = num(&out["resolution"]);
	let idle_kib = fastest(&out, "idle", "kib");
	let walk_kib = fastest(&out, "walk", "kib");
	assert!(idle_kib < IDLE_KIB, "standing still with Autopilot on allocated {idle_kib:.1} KiB a second, budget {IDLE_KIB}: {report}");
	assert!(walk_kib < WALK_KIB, "walking with Autopilot on allocated {walk_kib:.1} KiB a second, budget {WALK_KIB}: {report}");
	if CPU_CLOCK {
		let idle_ms = fastest(&out, "idle", "ms");
		let walk_ms = fastest(&out, "walk", "ms");
		let frame = fastest(&out, "idle", "worst").max(fastest(&out, "walk", "worst"));
		assert_timing!(idle_ms < IDLE_MS * scale + slack, "standing still with Autopilot on took {idle_ms:.3} ms a second, budget {IDLE_MS}: {report}");
		assert_timing!(walk_ms < WALK_MS * scale + slack, "walking with Autopilot on took {walk_ms:.3} ms a second, budget {WALK_MS}: {report}");
		assert_timing!(frame < FRAME_MS * scale + slack, "a frame with Autopilot on took {frame:.3} ms, budget {FRAME_MS}: {report}");
	}
	println!("{report}; reference scale {scale:.3}");
}

/// The step order search (Core/StepOrder.lua) over a full window of eight steps, in XP mode, the player somewhere new
/// each time (a walking poll: the memo cannot answer): the Lua VM instructions of one search, the same on every
/// machine. Measured on next 7beee85f (2026-12-02): 464,000 before the search read its tables in place, 209,000 after.
const SEARCH_INSTRUCTIONS: f64 = 260_000.0;

#[test]
fn a_step_order_search_over_a_full_window_stays_within_its_instruction_budget() {
	let script = r#"
local O = Polestar.StepOrder
local n = 8
local seed = 7
local function rnd() seed = (seed * 1103515245 + 12345) % 2147483648; return seed / 2147483648 end
for i = 1, n do
	O.ex[i], O.ey[i] = rnd() * 1000, rnd() * 1000
	O.ox[i], O.oy[i] = O.ex[i] + rnd() * 40, O.ey[i] + rnd() * 40
	O.xp[i], O.work[i] = 100 + math.floor(rnd() * 400), 20 + rnd() * 100
	O.need[i] = O.need[i] or {}
	for j = 1, O.MAX do O.need[i][j] = j < i and (i + j) % 5 == 0 or false end
end
O.per, O.byXp, O.keep, O.tx, O.ty = 0.14, true, nil, 500, 500
O.Best(n, 1, 1)
local count, steps = 0, 20
debug.sethook(function() count = count + 1 end, "", 1000)
for k = 1, steps do O.Best(n, 10 * k, 3 * k) end
debug.sethook()
emit({ instructions = count * 1000 / steps })
"#;
	let out = emitted(&RunAddon { stubs: vec!["stub_world.lua"], addons: vec![Addon::files("Polestar", &["Core/Core.xml"])], script: script.into(), ..Default::default() }).remove(0);
	let n = num(&out["instructions"]);
	assert!(n < SEARCH_INSTRUCTIONS, "a search of eight steps took {n:.0} VM instructions, budget {SEARCH_INSTRUCTIONS}: {out}");
	println!("{out}");
}
