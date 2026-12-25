//! Free mode's pick, simulated end to end (run by hand, `--ignored --nocapture`): random quest logs on one map, and a
//! player who walks the arrow's way in steps of 3 seconds, does the work of the quest it names and hands it in.
//! One line for each scenario and pick: `FREEPICK <scenario> <pick> <seconds> <yards> <turns> <xp-weighted seconds>
//! <left> <turns back>`. `turns` counts the arrow naming another quest before the work at the last one was done.
//! `turns back` counts those that went back to the quest just left, with no work done in between (A, B, A).
//! `left` counts the quests not handed in (0 for a whole run).
//!
//! To compare two versions of the addon, play the same seeds in two checkouts and compare the lines: the binary
//! reads the addon of the checkout it runs in. To compare one number, set SIM_LUA: it is Lua that runs once Free
//! mode is loaded, before the run starts (`HopHopQuest.FreeOrder.BALANCED.beside = -1` counts a quest beside the
//! stop as left again; `HopHopQuest.FreeTurn.Barred = function() end` switches the turn rule off).
//! SIM_SEED (default 1), SIM_N scenarios (default 40), SIM_FROM first scenario (default 0), SIM_PICKS (default
//! near,xp,balanced).
use forge_addontest::codex::{fixture, write_codex_pack, CodexOpts};
use forge_addontest::{emitted, Addon, RunAddon};
use serde_json::{json, Value};

struct Rng(u64);
impl Rng {
	fn next(&mut self) -> f64 {
		self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
		((self.0 >> 33) as f64) / ((1u64 << 31) as f64)
	}
	fn range(&mut self, a: f64, b: f64) -> f64 {
		a + (b - a) * self.next()
	}
	fn pick(&mut self, n: usize) -> usize {
		((self.next() * n as f64) as usize).min(n - 1)
	}
}

const POOL: usize = 40;

#[test]
#[ignore]
fn free_pick_sim() {
	let env = |k: &str, d: u64| std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
	let (seed, scenarios, from) = (env("SIM_SEED", 1), env("SIM_N", 40) as usize, env("SIM_FROM", 0) as usize);
	let picks_env = std::env::var("SIM_PICKS").unwrap_or_else(|_| "near,xp,balanced".into());
	let mut rng = Rng(seed);
	let mut codex = fixture("free-mode.json");
	let mut npcs = serde_json::Map::new();
	let mut quests = serde_json::Map::new();
	let hubs: Vec<(f64, f64)> = (0..5).map(|_| (rng.range(10.0, 90.0), rng.range(10.0, 90.0))).collect();
	let camps: Vec<(f64, f64)> = (0..8).map(|_| (rng.range(8.0, 92.0), rng.range(8.0, 92.0))).collect();
	for (i, h) in hubs.iter().enumerate() {
		npcs.insert(
			(5000 + i).to_string(),
			json!({"id": 5000 + i, "name": format!("Hub{i}"), "level": 30, "levelMax": 30, "faction": "A", "rare": false, "elite": false, "boss": false, "instance": null, "roles": [], "spawns": [{"map": 9001, "x": h.0, "y": h.1, "f": "e"}]}),
		);
	}
	let mut meta = Vec::new();
	for i in 0..POOL {
		let qid = 7000 + i;
		let s = rng.pick(hubs.len());
		let e = if rng.next() < 0.7 { s } else { rng.pick(hubs.len()) };
		let (cx, cy) = if rng.next() < 0.65 {
			let c = camps[rng.pick(camps.len())];
			(c.0 + rng.range(-3.0, 3.0), c.1 + rng.range(-3.0, 3.0))
		} else {
			(rng.range(8.0, 92.0), rng.range(8.0, 92.0))
		};
		let count = 3 + rng.pick(8);
		let xp = (600.0 + rng.range(0.0, 1800.0)).round();
		let work = rng.range(15.0, 40.0);
		let mob = 6000 + i;
		npcs.insert(
			mob.to_string(),
			json!({"id": mob, "name": format!("Mob{i}"), "level": 19, "levelMax": 19, "faction": null, "rare": false, "elite": false, "boss": false, "instance": null, "roles": [],
				"spawns": [{"map": 9001, "x": cx, "y": cy, "f": "e"}, {"map": 9001, "x": cx + 0.5, "y": cy + 0.5, "f": "e"}]}),
		);
		quests.insert(
			qid.to_string(),
			json!({"id": qid, "title": format!("Quest{i}"), "level": 20, "minLevel": 15, "faction": "A", "races": null, "classes": null,
				"start": {"npc": [5000 + s], "object": [], "item": []}, "end": {"npc": [5000 + e], "object": []},
				"objectives": [{"type": "kill", "id": mob, "count": count, "text": format!("Mob{i}")}], "pre": [], "preAny": [], "zone": 9001, "rewards": [], "choices": [], "xp": xp}),
		);
		meta.push((qid, count, xp, work));
	}
	codex["npcs"] = Value::Object(npcs);
	codex["quests"] = Value::Object(quests);
	let pack = write_codex_pack(&codex, &CodexOpts::default());
	let frames = {
		let mut out = String::new();
		for (id, fr) in codex["frames"].as_object().unwrap() {
			out += &format!("w.addMap({id}, {{ name = \"m{id}\", c = {}, left = {}, right = {}, top = {}, bottom = {} }})\n", fr["c"], fr["left"], fr["right"], fr["top"], fr["bottom"]);
		}
		out
	};
	let qtable: String = meta.iter().map(|(q, c, x, w)| format!("[{q}] = {{ count = {c}, xp = {x}, work = {w:.2}, title = \"Quest{}\" }},", q - 7000)).collect::<Vec<_>>().join("\n");
	for sc in 0..from + scenarios {
		let n = 6 + rng.pick(3);
		let mut idx: Vec<usize> = (0..POOL).collect();
		for i in 0..n {
			let j = i + rng.pick(POOL - i);
			idx.swap(i, j);
		}
		let log: Vec<usize> = idx[..n].iter().map(|i| 7000 + i).collect();
		let (sx, sy) = (rng.range(10.0, 90.0), rng.range(10.0, 90.0));
		if sc < from {
			continue;
		}
		for mode in picks_env.split(',') {
			let script = format!(
				r#"
local E, F = HopHopQuest.Engine, HopHopQuest.Free
local Q = {{ {qtable} }}
local LOG = {{ {log} }}
HopHopQuest.Set("free.pick", "{mode}")
HopHopQuest.Set("free.hints", false)
for _, q in ipairs(LOG) do w.accept(q, {{ {{ text = "Mob" .. (q - 7000) .. " slain: 0/" .. Q[q].count, required = Q[q].count }} }}, Q[q].title) end
stub.advance(1)
assert(F.Start())
stub.advance(1)
{extra}
F.Stop()
stub.advance(1)
assert(F.Start())
stub.advance(1)
local px, py, t, left, yards, xps, xpw, turns = {sx}, {sy}, 0, #LOG, 0, 0, 0, 0
local last, done, prev, aba = nil, {{}}, nil, 0
local guard = 0
while left > 0 and guard < 3000 do
	guard = guard + 1
	local wp = E.GetWaypoint()
	local q = wp and wp.quest
	if not (q and Q[q] and w.log[q]) then break end
	if last and last ~= q and not done[last] then
		turns = turns + 1
		if prev and prev == q then aba = aba + 1 end
		prev = last
	end
	last = q
	local dx, dy = (wp.x - px) * 20, (wp.y - py) * 20
	local d = math.sqrt(dx * dx + dy * dy)
	if d > 21 then
		px, py = px + dx / d * 21 / 20, py + dy / d * 21 / 20
		yards, t = yards + 21, t + 3
		w.moveTo(9001, px, py)
		stub.advance(3)
	else
		yards, t = yards + d, t + d / 7
		px, py = wp.x, wp.y
		w.moveTo(9001, px, py)
		if wp.kind == "turnin" then
			t = t + 5
			xps = xps + Q[q].xp
			xpw = xpw + Q[q].xp * t
			left = left - 1
			done[q] = true
			last, prev = nil, nil
			w.turnIn(q)
		else
			t = t + Q[q].count * Q[q].work
			w.finish(q)
			last, prev = nil, nil
		end
		stub.advance(1)
	end
end
emit({{ t = t, yards = yards, turns = turns, aba = aba, xpmean = xps > 0 and xpw / xps or 0, left = left }})
"#,
				qtable = qtable,
				log = log.iter().map(|q| q.to_string()).collect::<Vec<_>>().join(","),
				mode = mode,
				sx = sx,
				sy = sy,
				extra = std::env::var("SIM_LUA").unwrap_or_default(),
			);
			let before = format!("{}\nlocal w = stub.world\n{frames}\nw.level, w.race, w.raceName, w.faction = 20, \"Human\", \"Human\", \"Alliance\"\nw.class, w.className = \"WARRIOR\", \"Warrior\"\nw.moveTo(9001, {sx}, {sy})\n", pack.stub_lua);
			let out = emitted(&RunAddon { stubs: vec!["stub_world.lua"], before, addons: vec![Addon::name("HopHopQuest")], saved: Default::default(), login: true, script });
			let r = &out[0];
			eprintln!("FREEPICK {sc} {mode} {:.1} {:.0} {} {:.1} {} {}", r["t"].as_f64().unwrap(), r["yards"].as_f64().unwrap(), r["turns"], r["xpmean"].as_f64().unwrap(), r["left"], r["aba"]);
		}
	}
}
