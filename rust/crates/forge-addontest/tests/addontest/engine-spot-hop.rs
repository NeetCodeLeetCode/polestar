//! The arrow hopped between spots of one goal within seconds (routing report 2026-12-06, Stranglethorn tigers: 45.00,15.00 /
//! 46.70,17.70 / 46.40,12.80 at 20:00:44, :48 and :50). The spots overlap (radius 40 to 59 yd, 60 to 130 yd apart), so a
//! hunter standing between them sits on the edge of "worked ground, near enough" for two spots at once. One shared hold
//! (Spots.holds) keeps a spot the arrow moved to until the hunter has walked 120 yd or 30 s have passed. The shards of
//! the third report (quest 605, searched spot by spot) flipped the same way. Real Core manifest, stub world.

use forge_addontest::{emitted, Addon, RunAddon, TEST_PACK, TEST_SOURCE};
use serde_json::Value;

// Stranglethorn here: 63 yd per map percent across (x), 42 down (y).
const WORLD: &str = r#"
local w = stub.world
w.addMap(1434, { name = "Stranglethorn Vale", c = 0, left = 3200, right = -3200, top = 2135, bottom = -2135 })
w.race, w.faction, w.class, w.className, w.level = "Tauren", "Horde", "DRUID", "Druid", 35
"#;

// The tiger goal's five automatic spots of forever/horde/30-40/03-stranglethorn-vale (x, y, radius, count).
const GUIDE: &str = r#"
HopHopQuest.RegisterGuide({ id = "test/tigers", pack = "test", title = "tigers", faction = "Horde", minLevel = 30, maxLevel = 40, zone = 1434, steps = {
	{ title = "Tigers", goals = {
		{ t = "kill", target = "Stranglethorn Tiger", npc = 682, count = 10, quest = 186, oi = 1, map = 1434, x = 45, y = 15, lvl = 33,
			spots = { { x = 45, y = 15, r = 40, n = 7 }, { x = 44, y = 13.4, r = 40, n = 1 }, { x = 46.4, y = 12.8, r = 40, n = 1 },
				{ x = 46.7, y = 17.7, r = 59, n = 6 }, { x = 47.7, y = 12.4, r = 55, n = 4 } } },
	} },
	{ goals = { { t = "level", level = 60 } } },
} })
-- Quest 605's shards of the same guide: searched one spot at a time (`spread`), three areas overlapping.
HopHopQuest.RegisterGuide({ id = "test/shards", pack = "test", title = "shards", faction = "Horde", minLevel = 30, maxLevel = 40, zone = 1434, steps = {
	{ title = "Shards", goals = {
		{ t = "interact", object = 31, objName = "Shard", count = 10, quest = 605, oi = 1, map = 1434, x = 34.2, y = 6.6, spread = true,
			spots = { { x = 34.2, y = 6.6, r = 47, n = 2 }, { x = 36.1, y = 7.5, r = 47, n = 2 }, { x = 30.7, y = 3.27, r = 39, n = 1 } } },
	} },
	{ goals = { { t = "level", level = 60 } } },
} })
"#;

fn run(script: &str, quest: u32) -> Value {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: format!("{WORLD}w.onQuest({quest}, {{ 10 }}); w.progress({quest}, 1, 3); w.moveTo(1434, 45, 15)"),
		addons: vec![Addon::files("HopHopQuest", &["Core/Core.xml"])],
		script: format!(
			r#"{TEST_PACK}
{TEST_SOURCE}
{GUIDE}
E = HopHopQuest.Engine
local w = stub.world
function arrow() local wp = E.GetWaypoint(); return wp and wp.x and (wp.x .. "," .. wp.y) or "none" end
stub.login()
HopHopQuest.Set("behavior.autoAccept", false)
HopHopQuest.Set("behavior.autoTurnin", false)
{script}"#
		),
		..Default::default()
	})
	.remove(0)
}

// A hunter: walks to a random point in a random spot, fights there, kills now and then, and sometimes runs on without a
// fight (the arrow's poll is not held by a fight then). Seeded, so a failure replays. -> moves { time, spot }
const HUNT: &str = r#"
E.SetGuide("GUIDE"); stub.advance(0.25)
local seed = SEED
local function rnd(n) seed = (seed * 1103515245 + 12345) % 2147483648; return seed % n end
local sx, sy = 63, 42
local places = PLACES
local px, py = START
w.moveTo(1434, px, py)
local t, kills = 0, 3
local moves, last = {}, arrow()
local why = "start"
HopHopQuest.Nav = HopHopQuest.Nav or {}
HopHopQuest.Nav.ArrowLog = { Because = function(text) why = text end }
local function step(dt)
	stub.advance(dt); t = t + dt
	local a = arrow()
	if a ~= last then moves[#moves + 1] = { t, a, why, px * sx, py * sy }; last = a end
end
while t < 240 do
	local p = places[rnd(#places) + 1]
	local tx = p[1] + (rnd(200) - 100) / 100 * p[3] * 0.8 / sx
	local ty = p[2] + (rnd(200) - 100) / 100 * p[3] * 0.8 / sy
	-- walk at 9 yd/s
	local dx, dy = (tx - px) * sx, (ty - py) * sy
	local d = math.sqrt(dx * dx + dy * dy)
	local n = math.max(1, math.floor(d / 4.5))
	for i = 1, n do px, py = px + (tx - px) / n, py + (ty - py) / n; w.moveTo(1434, px, py); step(0.5) end
	if rnd(3) > 0 then
		stub.inCombat = true
		for _ = 1, 6 + rnd(6) do step(0.5) end
		stub.inCombat = false
		if rnd(2) == 0 and kills < 9 then kills = kills + 1; w.progress(QUEST, 1, kills) end
	end
	for _ = 1, rnd(8) do step(0.5) end
end
emit(moves)
"#;

// The two fixtures: the tiger camps of report 1 and the shard areas of report 3.
const TIGERS: (&str, u32, &str, &str) = ("test/tigers", 186, "{ { 45, 15, 40 }, { 44, 13.4, 40 }, { 46.4, 12.8, 40 }, { 46.7, 17.7, 59 }, { 47.7, 12.4, 55 } }", "45, 15");
const SHARDS: (&str, u32, &str, &str) = ("test/shards", 605, "{ { 34.2, 6.6, 47 }, { 36.1, 7.5, 47 }, { 30.7, 3.27, 39 } }", "34.2, 6.6");

type Move = (f64, String, f64, f64);

fn hunt(fixture: (&str, u32, &str, &str), seed: u32) -> Vec<Move> {
	let (guide, quest, places, start) = fixture;
	let script = HUNT.replace("SEED", &seed.to_string()).replace("GUIDE", guide).replace("QUEST", &quest.to_string()).replace("PLACES", places).replace("START", start);
	let out = run(&script, quest);
	out.as_array().unwrap().iter().map(|m| (m[0].as_f64().unwrap(), format!("{} {}", m[1].as_str().unwrap(), m[2].as_str().unwrap()), m[3].as_f64().unwrap(), m[4].as_f64().unwrap())).collect()
}

// Walking from one spot's edge to the next takes the hunter over 12 s (150 yd at 9 yd/s): a return inside it is a flicker.
const FLICKER: f64 = 12.0;

// Over four minutes of hunting among overlapping spots the arrow never flickers back within seconds, and moves again
// within the hold only after the hunter has walked 120 yd.
#[test]
fn a_hunt_among_overlapping_spots_never_bounces_the_arrow_within_the_hold() {
	for (fixture, seed) in [TIGERS, SHARDS].into_iter().flat_map(|f| (1..=12).map(move |s| (f, s))) {
		let moves = hunt(fixture, seed);
		let bounces: Vec<_> = moves.windows(3).filter(|m| m[2].0 - m[0].0 < FLICKER && m[2].1.split(' ').next() == m[0].1.split(' ').next()).collect();
		assert!(bounces.is_empty(), "{} seed {seed}: a bounce within {FLICKER} s {bounces:?} in {moves:?}", fixture.0);
		// Each move within the hold of the one before follows a walk of at least HOLD_MOVE yards (less a step of slack).
		let early: Vec<_> = moves.windows(2).filter(|m| m[1].0 - m[0].0 < 30.0 && (m[1].2 - m[0].2).hypot(m[1].3 - m[0].3) < 100.0).collect();
		assert!(early.is_empty(), "{} seed {seed}: a move inside the hold with no walk {early:?} in {moves:?}", fixture.0);
	}
}

// The numbers behind the hold: moves and bounces of 12 seeded four-minute hunts a fixture (run with --nocapture).
#[test]
#[ignore = "prints numbers, asserts nothing"]
fn the_hold_in_numbers() {
	for fixture in [TIGERS, SHARDS] {
		let (mut moves, mut bounces, mut early) = (0, 0, 0);
		for seed in 1..=12 {
			let m = hunt(fixture, seed);
			moves += m.len();
			early += m.windows(2).filter(|w| w[1].0 - w[0].0 < 30.0 && (w[1].2 - w[0].2).hypot(w[1].3 - w[0].3) < 100.0).count();
			bounces += m.windows(3).filter(|w| w[2].0 - w[0].0 < FLICKER && w[2].1.split(' ').next() == w[0].1.split(' ').next()).count();
		}
		eprintln!("NUMBERS {}: {moves} moves, {bounces} bounces within {FLICKER} s, {early} moves inside 30 s with under 100 yd walked, in 12 hunts of 4 minutes", fixture.0);
	}
}
