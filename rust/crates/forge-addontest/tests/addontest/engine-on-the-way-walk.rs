//! Autopilot from A to B with a quest on the way (the user's words, 2026-12-02: "if im going from point a to point b
//! and quest C is on the way might as well kill those bears on the way to get hearts until i get to point b", and "i
//! dont want the flip flop to happen"). A simulated player follows only the arrow at 7 yd/s and fights the bears it
//! walks near. Real Core manifest, stub world. Elwynn here is 30 yd per map percent on x and 20 yd on y.

use forge_addontest::{emitted, Addon, RunAddon, TEST_PACK, TEST_SOURCE};
use serde_json::Value;

const WORLD: &str = r#"
local w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.level = 5
w.zone, w.subzone = "Elwynn Forest", ""
w.moveTo(1429, 47.6, 45)
w.onQuest(33, { 8 }, "Wolves Across the Border")
w.onQuest(60, { 8 }, "Far Kobolds")
w.onQuest(7, { { text = "Bear Heart: 0/8", type = "item", required = 8, fulfilled = 0 } }, "Bear Hearts")
"#;

// A: the player at (47.6, 45). B: the wolves 800 yd south. Then kobolds far east, then the guide's own bear step, then
// the hand-ins. The bears live in four camps beside the way from A to B, two each.
const GUIDE: &str = r#"
HopHopQuest.RegisterGuide({ id = "test/walk", pack = "test", title = "Walk", minLevel = 1, maxLevel = 10, steps = {
	{ title = "Wolves", goals = { { t = "kill", target = "Young Wolf", npc = 299, count = 8, quest = 33, oi = 1, map = 1429, x = 47.6, y = 85 } } },
	{ title = "Kobolds", goals = { { t = "kill", target = "Kobold", npc = 6, count = 8, quest = 60, oi = 1, map = 1429, x = 90, y = 85 } } },
	{ title = "Bears", goals = { { t = "collect", item = 900, itemName = "Bear Heart", count = 8, quest = 7, oi = 1, map = 1429, x = 49, y = 52,
		spread = true, spots = { { x = 49, y = 52, r = 30, n = 2 }, { x = 46.5, y = 60, r = 30, n = 2 }, { x = 49, y = 68, r = 30, n = 2 }, { x = 46.5, y = 76, r = 30, n = 2 } } } } },
	{ title = "Hand in", goals = { { t = "turnin", quest = 33, title = "Wolves Across the Border" }, { t = "turnin", quest = 60, title = "Far Kobolds" }, { t = "turnin", quest = 7, title = "Bear Hearts" } } },
} })
QUEST = { ["1:1"] = 33, ["2:1"] = 60 }
BEARS = { { x = 49, y = 52, n = 2 }, { x = 46.5, y = 60, n = 2 }, { x = 49, y = 68, n = 2 }, { x = 46.5, y = 76, n = 2 } }
"#;

// Walk where the arrow leads; a bear camp within 35 yd costs 8 s and gives one heart. Returns the arrow's targets in
// order with the second each began, the hearts at B, the seconds to B and the flips (A, B, A within 30 s).
const WALK: &str = r#"
E = HopHopQuest.Engine
w = stub.world
XP = { [7] = 400, [33] = 400, [60] = 400 }; GetQuestLogRewardXP = function(id) return XP[id] end
DEBUG = nil
local hearts, secs, atB, heartsAtB = 0, 0, nil, nil
local seen, times = {}, {}
local function bears()
	for _, b in ipairs(BEARS) do
		if b.n > 0 and hearts < 8 then
			local dx, dy = (b.x - w.x) * 30, (b.y - w.y) * 20
			if dx * dx + dy * dy <= 35 * 35 then
				b.n, hearts = b.n - 1, hearts + 1
				w.log[7].objectives[1].text = "Bear Heart: " .. hearts .. "/8"
				w.progress(7, 1, hearts)
				stub.advance(8); secs = secs + 8
				return true
			end
		end
	end
	return false
end
while secs < 900 do
	local x = E.GetWaypoint()
	if not x then break end
	local key = x.stepIndex .. ":" .. x.goalIndex .. (x.via and "v" or "") .. "(" .. math.floor(x.x * 10) / 10 .. "," .. math.floor(x.y * 10) / 10 .. ")"
	if key ~= seen[#seen] then seen[#seen + 1] = key; times[#times + 1] = math.floor(secs) end
	if not atB and math.abs(w.y - 85) < 1 and math.abs(w.x - 47.6) < 1 then atB, heartsAtB = math.floor(secs), hearts end
	if not bears() then
		local dx, dy = (x.x - w.x) * 30, (x.y - w.y) * 20
		local d = math.sqrt(dx * dx + dy * dy)
		if d <= 5 then
			local q = QUEST[x.stepIndex .. ":" .. x.goalIndex]
			if DEBUG and x.stepIndex == 3 then DEBUG = DEBUG - 1; if DEBUG == 0 then emit({ stuck = secs, at = w.x .. "," .. w.y, hearts = hearts }) end end
			if q and w.log[q] then w.finish(q) elseif x.stepIndex == 4 then
				for _, id in ipairs({ 33, 60, 7 }) do if w.log[id] and (id ~= 7 or hearts >= 8) then w.turnIn(id) end end
			end
			stub.advance(0.6); secs = secs + 0.6
		else
			local step = math.min(d, 3.5)
			w.moveTo(1429, w.x + dx / d * step / 30, w.y + dy / d * step / 20)
			stub.advance(0.5); secs = secs + 0.5
		end
	end
end
local flips = 0
for i = 3, #seen do if seen[i] == seen[i - 2] and times[i] - times[i - 2] <= 30 then flips = flips + 1 end end
local path = {}
for i = 1, #seen do path[i] = seen[i] .. "@" .. times[i] end
emit({ path = table.concat(path, " "), hearts = hearts, atB = atB or false, heartsAtB = heartsAtB or false, secs = math.floor(secs), flips = flips })"#;

fn walk(setup: &str) -> Value {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: WORLD.into(),
		addons: vec![Addon::files("HopHopQuest", &["Core/Core.xml"])],
		saved: vec![("HopHopQuest".into(), r#"HopHopQuestCharDB = { schema = 1, guide = "test/walk" }"#.into())],
		script: [TEST_PACK, TEST_SOURCE, GUIDE, "stub.login()", r#"stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)"#, setup, WALK].join("\n"),
		..Default::default()
	})
	.remove(0)
}

const AUTOPILOT: &str = r#"HopHopQuest.Set("behavior.fastestXp", true); stub.advance(1.2)"#;

// The bear spots the arrow led to before the player first stood at B, as their y (south is larger).
fn bear_spots_before_b(out: &Value) -> Vec<f64> {
	let mut ys = Vec::new();
	for hop in out["path"].as_str().unwrap().split(' ') {
		if hop.starts_with("1:1") {
			break;
		}
		if let Some(rest) = hop.strip_prefix("3:1(") {
			ys.push(rest.split([',', ')']).nth(1).unwrap().parse().unwrap());
		}
	}
	ys
}

#[test]
fn with_autopilot_the_bears_on_the_way_are_done_on_the_walk_to_b_and_the_arrow_never_turns_back() {
	let out = walk(AUTOPILOT);
	assert_eq!(out["flips"], 0, "no flip-flop: {out}");
	assert_eq!(out["heartsAtB"], 8, "the camps on the way give every heart before B: {out}");
	let ys = bear_spots_before_b(&out);
	assert!(ys.windows(2).all(|w| w[1] > w[0]), "camp after camp toward B, never back: {ys:?} {out}");
	// The direct walk is 114 s; eight bears are 64 s. Each cleared camp waits Own.AIM_IDLE (20 s) at most.
	let at_b = out["atB"].as_i64().unwrap();
	assert!(at_b <= 300, "B reached in {at_b} s: {out}");
}

#[test]
fn without_autopilot_the_guide_walks_to_b_first() {
	let out = walk("");
	assert!(out["path"].as_str().unwrap().starts_with("1:1"), "{out}");
	assert_eq!(out["flips"], 0, "{out}");
}
