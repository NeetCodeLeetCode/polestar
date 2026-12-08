//! Stutter budgets from a StutterAlert report (2026-12-04, 40 hours of play): HopHopQuest was named for 2667 hitches, the
//! longest 562 ms. Each test here holds one cause the report points at to a count of Lua VM instructions on the
//! instruction clock of tests/lua/profile.lua (the same on every run and every machine) and to a count of the game
//! calls the cause makes, so none flakes.

use forge_addontest::codex::{write_codex_pack, CodexOpts, CodexPack};
use forge_addontest::{emitted, Addon, RunAddon, TEST_PACK};
use serde_json::{json, Value};

/// A world of `zones` zones in a row, 2,000 yards across, each with `quests` quests for levels 17 to 23 given by 20
/// givers: the shape of the real Codex around a level 20 character, at a size the stub can load in a second.
fn world(zones: usize, quests: usize) -> Value {
	let mut frames = serde_json::Map::new();
	let mut names = serde_json::Map::new();
	let mut npcs = serde_json::Map::new();
	let mut qs = serde_json::Map::new();
	for z in 0..zones {
		let map = 9001 + z as i64;
		let left = 1000 - 2000 * z as i64;
		frames.insert(map.to_string(), json!({ "c": 0, "left": left, "right": left - 2000, "top": 1000, "bottom": -1000 }));
		names.insert(map.to_string(), json!({ "id": map, "name": format!("Zone {z}") }));
		for k in 0..20 {
			let id = 20000 + z * 100 + k;
			let (x, y) = (5 + (k * 37 + z * 11) % 90, 5 + (k * 53 + z * 7) % 90);
			npcs.insert(
				id.to_string(),
				json!({ "id": id, "name": format!("Giver {z}-{k}"), "level": 30, "levelMax": 30, "faction": "A",
				"rare": false, "elite": false, "boss": false, "instance": null, "roles": [], "spawns": [{ "map": map, "x": x, "y": y, "f": "e" }] }),
			);
		}
		for j in 0..quests {
			let id = 100000 + z * 1000 + j;
			qs.insert(
				id.to_string(),
				json!({ "id": id, "title": format!("Quest {z}-{j}"), "level": 21 + (j % 3), "minLevel": 15, "faction": "A",
				"races": null, "classes": null, "start": { "npc": [20000 + z * 100 + j % 20], "object": [], "item": [] },
				"end": { "npc": [20000 + z * 100 + j % 20], "object": [] }, "objectives": [], "pre": [], "preAny": [], "zone": map,
				"rewards": [], "choices": [], "xp": 1500 + (j % 7) * 100 }),
			);
		}
	}
	json!({ "meta": { "schema": 1, "builtAt": "2026-11-25T00:00:00Z" }, "frames": frames, "zones": names, "factions": {}, "objects": {},
		"instances": {}, "spells": {}, "npcs": npcs, "items": {}, "quests": qs })
}

fn maps(codex: &Value) -> String {
	let mut out = String::new();
	for (id, f) in codex["frames"].as_object().unwrap() {
		out += &format!("w.addMap({id}, {{ name = \"Zone {id}\", c = 0, left = {}, right = {}, top = {}, bottom = {} }})\n", f["left"], f["right"], f["top"], f["bottom"]);
	}
	out
}

const GUIDES: &str = r#"
HopHopQuest.RegisterGuide({ id = "test/far", pack = "test", title = "Far", minLevel = 1, maxLevel = 60, steps = {
	{ title = "Far away", goals = { { t = "goto", map = 9020, x = 50, y = 50, text = "Far camp" } } },
} })
"#;

fn run(script: &str) -> Value {
	let codex = world(24, 60);
	let pack: CodexPack = write_codex_pack(&codex, &CodexOpts::default());
	let before = format!(
		"{}\nlocal w = stub.world\n{}\nw.level, w.race, w.raceName, w.faction = 20, \"Human\", \"Human\", \"Alliance\"\nw.class, w.className = \"WARRIOR\", \"Warrior\"\nw.moveTo(9001, 10, 90)",
		pack.stub_lua,
		maps(&codex)
	);
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua", "profile.lua"],
		before,
		addons: vec![Addon::name("HopHopQuest")],
		login: true,
		script: format!("{TEST_PACK}\n{GUIDES}\nstub.advance(0.5)\n{script}"),
		..Default::default()
	})
	.remove(0)
}

/// The Next stop look (UI/NextStopCard.lua) every 20 seconds with nothing to show, in a world of 24 zones and 1,440
/// quests: the worst frame of a minute on the instruction clock, and the plans a minute makes. Before this the look
/// made its 12 route plans in one frame, every 20 seconds: 107 ms a frame here, 36 plans a minute. Now the first look of a spot
/// plans 12 trips one a frame (the worst frame 15 ms), the looks after it plan none (6 ms).
const LOOK_FRAME_MS: f64 = 19.0;
const LOOK_PLANS_A_MINUTE: f64 = 16.0;

#[test]
fn the_next_stop_look_plans_a_few_trips_a_frame_and_a_minute_of_looks_from_one_spot_plans_each_trip_once() {
	let out = run(r#"
local E, NSC, P, w = HopHopQuest.Engine, HopHopQuest.UI.NextStopCard, stub.profile, stub.world
HopHopQuest.Hands.On = function() return false end
HopHopQuest.Set("fork.betterWay", false)
E.SetGuide("test/far"); stub.advance(1)
HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1)
NSC.Look(); stub.advance(1); NSC.Look(); stub.advance(1) -- the scan of the Codex, a slice a frame
stub.advance(30)
local plans = 0
local est = HopHopQuest.Nav.EstimateTravel
HopHopQuest.Nav.EstimateTravel = function(...) plans = plans + 1 return est(...) end
P.reset()
P.start({ instructions = true })
local worst = 0
for i = 1, 1200 do -- 60 seconds of frames of 0.05 s
	local f = P.total()
	stub.advance(0.05)
	local d = P.total() - f
	if d > worst then worst = d end
end
emit({ worst = worst, plans = plans, why = HopHopQuest.NextStopLog.Last().why })
"#);
	let report = format!("{out}");
	let worst = out["worst"].as_f64().unwrap();
	let plans = out["plans"].as_f64().unwrap();
	assert_eq!(out["why"], "no card: staying here pays the most", "the looks ran and ranked: {report}");
	assert!(worst < LOOK_FRAME_MS, "the worst frame of a minute of looks took {worst:.2} ms, budget {LOOK_FRAME_MS}: {report}");
	assert!(plans < LOOK_PLANS_A_MINUTE, "a minute of looks from one spot made {plans} route plans, budget {LOOK_PLANS_A_MINUTE}: {report}");
}

const PLATE_BEFORE: &str = r#"
local w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.moveTo(1429, 48, 40)
w.titles[7] = "Kobold Camp Cleanup"
w.complete({ 783 }); w.setLevel(4)
"#;

fn run_plates(script: &str) -> Value {
	use forge_addontest::questdb::{build_db, fixture_dir};
	let db = build_db(&fixture_dir());
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua", "stub_quests.lua", "profile.lua"],
		before: format!("stub.quests.dbFiles = {}\n{PLATE_BEFORE}", db.lua_files()),
		addons: vec![Addon::name("HopHopQuest")],
		// The install window does not open in the middle of the figures.
		saved: vec![("HopHopQuest".into(), "HopHopQuestDB = { schema = 1, welcomeSeen = 1 }; HopHopQuestCharDB = { schema = 1, welcomeSeen = 1 }".into())],
		script: format!("local w, sq, Q = stub.world, stub.quests, HopHopQuest.QuestDB\nsq.installPins()\nstub.login()\nstub.advance(0.3)\n{script}"),
		..Default::default()
	})
	.remove(0)
}

/// Five mobs of a quest with a count come into range at once, on plates that hold a busy plate addon's frames (a
/// chain of four, and 24 aura buttons of seven frames each, two texts to a frame), and then the quest's progress
/// changes six times (six kills of a pull): the instruction clock and the Lua garbage of each. Before this the icons'
/// walk of the plates' frames made a table and a closure for each frame, twice for each plate that came and again for
/// each plate at every progress change: 10.4 ms and 421 KiB for the plates, 29 ms and 908 KiB for the six changes.
const PLATES_MS: f64 = 12.0;
const PLATES_KIB: f64 = 200.0;
const PROGRESS_MS: f64 = 18.0;
const PROGRESS_KIB: f64 = 200.0;

#[test]
fn five_quest_mobs_on_busy_plates_walk_the_frames_once_and_a_kill_does_not_walk_them_again() {
	let out = run_plates(
		r#"
local P = stub.profile
HopHopQuest.Set("qol.nameplateIcons", true)
w.accept(7, { { text = "Kobold Vermin slain: 0/10", type = "monster", required = 10 } })
w.progress(7, 1, 3)
stub.advance(0.3)
local function frame(parent, depth)
	local f = CreateFrame("Frame", nil, parent)
	f:SetSize(100, 10)
	for r = 1, 2 do f:CreateFontString(nil, "OVERLAY"):SetText("x") end
	if depth > 0 then for k = 1, 2 do frame(f, depth - 1) end end
	return f
end
local function busy(plate)
	local holder = CreateFrame("Frame", nil, plate)
	local root = CreateFrame("Frame", nil, holder)
	local box = CreateFrame("Frame", nil, root)
	local bar = CreateFrame("StatusBar", nil, box)
	bar:SetSize(120, 12)
	for i = 1, 24 do frame(root, 2) end
end
-- The plates are built first; the figures are of the handlers alone.
for n = 1, 5 do sq.silentPlate("nameplate" .. n, 6); busy(C_NamePlate.GetNamePlateForUnit("nameplate" .. n)) end
local gc = collectgarbage
local function measure(fn)
	gc("collect"); gc("stop")
	local k0 = gc("count")
	local ms = P.measure(fn)
	local kib = gc("count") - k0
	gc("restart")
	return ms, kib
end
P.start({ instructions = true })
local r = {}
r.ms, r.kib = measure(function()
	for n = 1, 5 do stub.fire("NAME_PLATE_UNIT_ADDED", "nameplate" .. n) end
	stub.advance(0.05)
end)
r.count = Q.NameplateCount("nameplate1")
r.pms, r.pkib = measure(function()
	for k = 4, 9 do
		w.progress(7, 1, k)
		stub.advance(0.3)
	end
end)
r.countAfter = Q.NameplateCount("nameplate1")
r.icons = #Q.NameplateIcons()
emit(r)
"#,
	);
	let f = |k: &str| out[k].as_f64().unwrap();
	assert_eq!(out["icons"], 5, "{out}");
	assert_eq!(out["count"], "3/10", "the count shows with the plate's second look: {out}");
	assert_eq!(out["countAfter"], "9/10", "a kill still moves the count: {out}");
	assert!(f("ms") < PLATES_MS, "five busy plates took {:.2} ms, budget {PLATES_MS}: {out}", f("ms"));
	assert!(f("kib") < PLATES_KIB, "five busy plates made {:.0} KiB of garbage, budget {PLATES_KIB}: {out}", f("kib"));
	assert!(f("pms") < PROGRESS_MS, "six progress changes on five busy plates took {:.2} ms, budget {PROGRESS_MS}: {out}", f("pms"));
	assert!(f("pkib") < PROGRESS_KIB, "six progress changes on five busy plates made {:.0} KiB, budget {PROGRESS_KIB}: {out}", f("pkib"));
}

/// Core/PlanSpread.lua on its own: the plans of a pass come a few a frame, the answer is the one a plain pass gives,
/// a newer run for the same owner replaces an older, and without Nav's estimate the pass runs at once.
#[test]
fn plan_spread_makes_the_plans_a_frame_apiece_and_gives_the_answer_a_plain_pass_gives() {
	let out = emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		addons: vec![Addon::files("HopHopQuest", &["Core/Core.xml"])],
		script: [
			TEST_PACK,
			r##"
local S = HopHopQuest.PlanSpread
local r = {}
-- No Nav: the pass runs at once.
HopHopQuest.TravelCost = function() return 7 end
S.Run("a", function() return 1, nil, 3 end, function(...) r.sync = select("#", ...) .. ":" .. tostring((select(3, ...))) end)
-- Nav with nothing cached: every trip is a plan.
local plans, per = 0, {}
HopHopQuest.Nav = { EstimateKnown = function() return false end, EstimateTravel = function(_, to) plans = plans + 1 return to.x * 10 end }
HopHopQuest.TravelCost = function(from, to) return HopHopQuest.Nav.EstimateTravel(from, to) end
local function pass()
	local sum = 0
	for x = 1, 6 do sum = sum + (HopHopQuest.TravelCost(nil, { map = 1, x = x, y = 1 }) or 0) end
	return sum, "ok"
end
local frames = 0
S.Run("b", pass, function(sum, tag) r.sum, r.tag, r.framesAtDone = sum, tag, frames end)
r.plansAtStart = plans
while S.Busy("b") and frames < 40 do frames = frames + 1; stub.advance(0.01); if plans > frames + 1 then r.burst = true end end
r.plans = plans
r.plain = (function() local s = 0 for x = 1, 6 do s = s + x * 10 end return s end)()
-- A newer run for the same owner replaces the older: only it is done.
local done = {}
S.Run("c", pass, function() done[#done + 1] = "old" end)
S.Run("c", pass, function() done[#done + 1] = "new" end)
stub.advance(1)
r.done = done
emit(r)
"##,
		]
		.join("\n"),
		..Default::default()
	})
	.remove(0);
	assert_eq!(out["sync"], "3:3");
	assert_eq!(out["sum"], 210, "{out}");
	assert_eq!(out["plain"], 210);
	assert_eq!(out["tag"], "ok");
	assert_eq!(out["plansAtStart"], 0, "the first pass only finds what is to plan: {out}");
	assert_eq!(out["plans"], 6);
	assert_ne!(out["burst"], true, "no frame made more than one plan: {out}");
	assert_eq!(out["done"], json!(["new"]));
}
