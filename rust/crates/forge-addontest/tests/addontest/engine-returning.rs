//! Returning characters for the scenario simulator (engine-scenarios.rs): a character that has played before installs
//! HopHopQuest for the first time, or comes back after a while. It has quests done, quests in its log, flight masters
//! and an inn, and it stands in its capital (or where it stopped).
//!
//! A start grows from a character of CHARS: that character plays from level 1 with Fastest XP, and its state is taken
//! when it reaches the start's level (ARROW.run's snapAt). A seed then makes the character's own mess. It did not do
//! a share (SKIP) of the quests of its last levels, nor the quests that follow on from those, and it holds some of
//! them (HELD) in its log. Seed 0 keeps the state as it was. The addon opens the guide it suggests first
//! (Guides.Suggest), as a player who clicks the first suggestion does, and the player follows the arrow for SPAN
//! levels.
//!
//! The yardstick is the same character's own run: the seconds it took from the start's level to the same end level,
//! with the guide's history and nothing skipped.
//!
//! `returning` plays every start. SCENARIO_SNAPS=<dir> keeps the snapshots (one JSON file each), so every build plays
//! the same starts. SCENARIO_OUT=<file> gets one JSON line a run. SCENARIO_ONLY=<part of a name>, SCENARIO_SEEDS=0-2,
//! SCENARIO_PLACE=city|left|wander, SCENARIO_ARMS=D,F, SCENARIO_OPEN=login|suggest|own|wander (login, the default: the
//! guide the addon opens by itself at the login; suggest: its first suggestion; own: the guide the character's own run
//! was in, as a player who goes on where they were; wander: the guide of the area it wandered into),
//! SCENARIO_ACCOUNT=new|old (old: a profile saved before, Skip grey quests off; new, the default: HopHopQuest's first
//! install).
//!
//! A wander (SCENARIO_PLACE=wander) is a character in the middle of play, not a mess: its own run's state at the level,
//! and then it ran off into the area of another leveling guide in reach and took WANDER_K of the quests it may take
//! there, in that guide's order. The seed picks the guide. It stands at the last giver. OPEN=own goes back to its
//! guide (today), OPEN=wander goes on in the guide of the area (the reroute card's Switch). The run's `wander` says
//! the guides and how many of the log's quests each holds (Core/Reroute.lua's count).

use super::engine_live_speed::Rng;
use super::engine_scenarios::{assert_rules, play, Scene, CHARS, FASTEST, LOGIN, SUGGEST, WANDER};
use serde_json::{json, Value};
use std::collections::HashSet;

/// The starts: (name, the character of CHARS it grew from, level). First the level 34 warlock on its first install.
pub(crate) const STARTS: &[(&str, &str, u32)] = &[
	("gnome-warlock-34", "gnome-warlock-1", 34),
	("undead-mage-34", "undead-mage-1", 34),
	("orc-warrior-15", "orc-warrior-1", 15),
	("orc-warrior-30", "orc-warrior-1", 30),
	("orc-warrior-45", "orc-warrior-1", 45),
	("human-paladin-15", "human-paladin-1", 15),
	("human-paladin-30", "human-paladin-1", 30),
	("human-paladin-45", "human-paladin-1", 45),
	// The Barrens report (2026-11-28): a Tauren Druid in The Barrens with quests in its log the route passed.
	("tauren-druid-21", "tauren-druid-1", 21),
];

/// The levels a returning character plays.
const SPAN: u32 = 5;
/// The share of its last levels' quests (the snapshot's `recent`) a returning character did not do.
const SKIP: f64 = 0.3;
/// Of the quests it did not do, at most this many are in its log, with nothing done on them.
const HELD: usize = 3;
/// The quest log holds this many quests.
const LOG_MAX: usize = 20;
/// The clock limit of a run: far more than SPAN levels take.
const SECONDS: u32 = 400_000;
/// The quests a wandering character takes in the area it wandered into.
const WANDER_K: usize = 4;

/// Lua text of a JSON value: a number, a string, a list or a table of fields.
fn lua(v: &Value) -> String {
	match v {
		Value::Null => "nil".into(),
		Value::Bool(b) => b.to_string(),
		Value::Number(n) => n.to_string(),
		Value::String(s) => format!("{s:?}"),
		Value::Array(a) => format!("{{ {} }}", a.iter().map(lua).collect::<Vec<_>>().join(", ")),
		Value::Object(o) => format!("{{ {} }}", o.iter().map(|(k, v)| format!("[{k:?}] = {}", lua(v))).collect::<Vec<_>>().join(", ")),
	}
}

/// A list of the JSON value, or an empty one (Lua's empty table comes as {}).
fn list(v: &Value) -> Vec<Value> {
	v.as_array().cloned().unwrap_or_default()
}

/// The quest ids of a list of numbers.
fn ids(v: &Value) -> Vec<u64> {
	list(v).iter().filter_map(Value::as_u64).collect()
}

/// A level's entry in a table keyed by level, whether it came as a list (from 1) or as fields.
fn at_level(v: &Value, level: u32) -> Option<f64> {
	match v {
		Value::Object(o) => o.get(&level.to_string()).and_then(Value::as_f64),
		Value::Array(a) => a.get(level as usize - 1).and_then(Value::as_f64),
		_ => None,
	}
}

fn character(name: &str) -> &'static (&'static str, &'static str, &'static str, &'static str, u32, &'static str) {
	CHARS.iter().find(|c| c.0 == name).unwrap_or_else(|| panic!("no character {name}"))
}

/// The state of a start's character at its level and the seconds its own run took from there to SPAN levels on:
/// { snap, levelAt, ref }. Kept in SCENARIO_SNAPS when it is set, and read from there when it is there.
pub(crate) fn snapshot(start: &(&str, &str, u32)) -> Value {
	let file = std::env::var("SCENARIO_SNAPS").ok().map(|d| std::path::Path::new(&d).join(format!("{}.json", start.0)));
	if let Some(text) = file.as_ref().and_then(|f| std::fs::read_to_string(f).ok()) {
		return serde_json::from_str(&text).expect("a snapshot file is JSON");
	}
	let c = character(start.1);
	let mut s = Scene::new(c.1, c.2, c.3, c.4, c.5).with(FASTEST);
	s.seconds = 1_500_000;
	s.stop_level = start.2 + SPAN;
	s.opts = format!("snapAt = {},", start.2);
	let m = play(&s);
	assert!(m["snap"].is_object(), "{}: the run did not reach level {} ({})", start.0, start.2, m["level"]);
	let from = at_level(&m["levelAt"], start.2).unwrap_or(0.0);
	let to = at_level(&m["levelAt"], start.2 + SPAN).unwrap_or(m["seconds"].as_f64().unwrap_or(0.0));
	let out = json!({ "snap": m["snap"], "levelAt": m["levelAt"], "ref": to - from });
	if let Some(f) = &file {
		std::fs::create_dir_all(f.parent().unwrap()).unwrap();
		std::fs::write(f, out.to_string()).unwrap();
	}
	out
}

/// The character's mess on a seed: the quests it has done and its log, from the snapshot. -> (done, log, dropped)
/// done: quest ids; log: { q, title, lines } entries; dropped: the recent quests it did not do.
fn mess(snap: &Value, seed: u64) -> (Vec<u64>, Vec<Value>, Vec<u64>) {
	let mut log = list(&snap["log"]);
	let mut done = ids(&snap["done"]);
	if seed == 0 {
		return (done, log, vec![]);
	}
	let recent = list(&snap["recent"]);
	// The quests in the log and the quests they need stay done: the log has them for a reason.
	let mut keep: HashSet<u64> = log.iter().flat_map(|e| ids(&e["pre"])).collect();
	for r in recent.iter().rev() {
		if keep.contains(&r["q"].as_u64().unwrap_or(0)) {
			keep.extend(ids(&r["pre"]));
		}
	}
	let mut rng = Rng(seed * 104_729 + 7);
	let mut dropped: HashSet<u64> = HashSet::new();
	let mut rolled = Vec::new();
	// In the order they were handed in, so a quest's prerequisites come before it.
	for r in &recent {
		let q = r["q"].as_u64().unwrap_or(0);
		let roll = rng.next() < SKIP;
		if keep.contains(&q) {
			continue;
		}
		if roll {
			dropped.insert(q);
			rolled.push(r.clone());
		} else if ids(&r["pre"]).iter().any(|p| dropped.contains(p)) {
			// It follows on from a quest it did not do.
			dropped.insert(q);
		}
	}
	// Some of them were taken and never finished: in the log, when their prerequisites are done.
	let mut held = 0;
	for r in rolled {
		if held >= HELD || log.len() >= LOG_MAX || rng.next() < 0.5 {
			continue;
		}
		if ids(&r["pre"]).iter().any(|p| dropped.contains(p)) {
			continue;
		}
		log.push(json!({ "q": r["q"], "title": r["title"], "lines": r["lines"] }));
		held += 1;
	}
	done.retain(|q| !dropped.contains(q));
	let mut dropped: Vec<u64> = dropped.into_iter().collect();
	dropped.sort_unstable();
	(done, log, dropped)
}

/// The capital a character comes back to: the inn its Hearthstone is bound at there.
fn capital(race: &str) -> &'static str {
	match race {
		"Human" => "Stormwind City",
		"Dwarf" | "Gnome" => "Ironforge",
		"NightElf" => "Darnassus",
		"Undead" => "Undercity",
		"Tauren" => "Thunder Bluff",
		_ => "Orgrimmar",
	}
}

/// How a returning character's guide opens: SCENARIO_OPEN.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Open {
	Login,
	Suggest,
	Own,
	Wander,
}

/// Where a returning character stands: SCENARIO_PLACE.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Place {
	/// At the inn of its capital.
	City,
	/// Where it stopped.
	Left,
	/// In the area of another guide, with some of its quests (WANDER_K).
	Wander,
}

impl Place {
	fn name(self) -> &'static str {
		match self {
			Place::City => "city",
			Place::Left => "left",
			Place::Wander => "wander",
		}
	}
}

/// The wander (Place::Wander): another leveling guide in reach that has at least `want` quests the character may take
/// (prerequisites handed in), picked by the seed; its first ones go in the log with their objective lines, and the
/// character stands at the last giver (WANDER_AT). WANDER = { from, guide, quests, cands }.
fn wander_lua(own: &str, level: u32, seed: u64) -> String {
	format!(
		r#"
	local G = HopHopQuest.Guides
	local player = {{ level = {level}, faction = w.faction, race = w.race, class = w.class }}
	local KIND = {{ kill = "monster", collect = "item", interact = "object", talk = "monster" }}
	local function preMet(goal)
		if type(goal.preAll) == "table" then for _, p in ipairs(goal.preAll) do if not w.completed[p] then return false end end end
		if type(goal.pre) == "table" and #goal.pre > 0 then
			for _, p in ipairs(goal.pre) do if w.completed[p] then return true end end
			return false
		end
		return true
	end
	local n = 0
	for _ in pairs(w.log) do n = n + 1 end
	local want = math.min({k}, {log_max} - n)
	local cands = {{}}
	for _, h in ipairs(G.List()) do
		local g = G.Get(h.id)
		local lo, hi = G.Levels(g, w.faction)
		if g and g.id ~= {own:?} and (g.category == nil or g.category == "Leveling") and G.GuideMatches(g, player)
			and (lo or 1) <= {level} + 1 and not (hi and {level} >= hi + 3) then
			local acc, objs, seen = {{}}, {{}}, {{}}
			for _, st in ipairs(G.Steps(g) or {{}}) do
				if G.Matches(st.only, player) then
					for _, goal in ipairs(st.goals or {{}}) do
						local q = goal.quest
						if q and G.Matches(goal.only, player) then
							if goal.t == "accept" and not seen[q] and not w.completed[q] and not w.log[q] and goal.map and goal.x and preMet(goal) then
								seen[q] = true
								acc[#acc + 1] = goal
							end
							if goal.oi then
								objs[q] = objs[q] or {{}}
								local o = objs[q][goal.oi] or {{ fulfilled = 0, required = 1, type = KIND[goal.t] or "event" }}
								o.required = math.max(o.required, goal.count or 1)
								objs[q][goal.oi] = o
							end
						end
					end
				end
			end
			if want > 0 and #acc >= want then cands[#cands + 1] = {{ g = g, acc = acc, objs = objs }} end
		end
	end
	table.sort(cands, function(a, b) return a.g.id < b.g.id end)
	local pick = cands[({seed} % math.max(#cands, 1)) + 1]
	WANDER = {{ from = {own:?}, guide = pick and pick.g.id, quests = {{}}, cands = #cands }}
	if pick then
		for i = 1, want do
			local goal = pick.acc[i]
			local ol, lines, top = pick.objs[goal.quest] or {{}}, {{}}, 0
			for k in pairs(ol) do if k > top then top = k end end
			for k = 1, top do lines[k] = ol[k] or {{ fulfilled = 0, required = 1, type = "event" }} end
			w.onQuest(goal.quest, lines, goal.title or goal.label or ("Quest " .. goal.quest))
			WANDER.quests[i] = goal.quest
			WANDER_AT = goal
		end
	end
"#,
		k = WANDER_K,
		log_max = LOG_MAX,
	)
}

/// After the login: how many of the log's quests the guide it came from and the guide of the area hold, and the guide
/// Core/Reroute.lua puts first (WANDER.heldFrom, heldTo, top). Nothing on a build without it.
const WANDER_COUNT: &str = r#"
do
	local R = HopHopQuest.Reroute
	if R and WANDER and WANDER.guide then
		local held, list = {}, R.Starts(HopHopQuest.Compat.GetPlayerInfo(), HopHopQuest.Engine, HopHopQuest.Guides)
		for _, e in ipairs(list) do held[e.id] = e.held end
		WANDER.heldFrom, WANDER.heldTo, WANDER.top = held[WANDER.from] or 0, held[WANDER.guide] or 0, list[1] and list[1].id
	end
end
"#;

/// The returning character's scene on a seed: its state before the login, where `place` puts it,
/// and its guide (`open`). -> (scene, dropped, held)
pub(crate) fn scene(start: &(&str, &str, u32), snap: &Value, seed: u64, place: Place, open: Open) -> (Scene, Vec<u64>, Vec<u64>) {
	scene_of(character(start.1), start, snap, seed, place, open)
}

/// `scene` for a character that is not in CHARS (a replay of a pasted report): its faction, race and class are `c`'s.
pub(crate) type Char = (&'static str, &'static str, &'static str, &'static str, u32, &'static str);
pub(crate) fn scene_of(c: &Char, start: &(&str, &str, u32), snap: &Value, seed: u64, place: Place, open: Open) -> (Scene, Vec<u64>, Vec<u64>) {
	// A wander is the run's own state: the seed picks the area, not a mess.
	let (done, log, dropped) = mess(snap, if place == Place::Wander { 0 } else { seed });
	let held: Vec<u64> = log[list(&snap["log"]).len()..].iter().filter_map(|e| e["q"].as_u64()).collect();
	let log: Vec<Value> = log.iter().map(|e| json!([e["q"], e["title"], e["lines"]])).collect();
	let bound = snap["bound"]["names"][0].as_str().map(String::from);
	let own = snap["guide"].as_str().unwrap_or("");
	let left = format!("map, x, y = {}, {}, {}\n\tRETURN_BOUND = {}", snap["map"], snap["x"], snap["y"], bound.map_or("nil".into(), |b| format!("SIM_TRAVEL.inn({b:?})")));
	let (wander, place) = match place {
		Place::City => (String::new(), format!("local inn = assert(SIM_TRAVEL.inn({:?}), \"no inn\")\n\tmap, x, y, RETURN_BOUND = inn.map, inn.x, inn.y, inn", capital(c.2))),
		Place::Left => (String::new(), left),
		Place::Wander => (wander_lua(own, start.2, seed), format!("{left}\n\tif WANDER_AT then map, x, y = WANDER_AT.map, WANDER_AT.x, WANDER_AT.y end")),
	};
	let world = format!(
		r#"do
	local w = stub.world
	SIM_TRAVEL.load(TRAVEL_DATA_FILE)
	for id, fr in pairs(SIM_TRAVEL.zones()) do if not w.maps[id] then w.addMap(id, fr) end end
	w.level, w.xp, w.xpMax = {level}, {xp}, {xp_max}
	for _, q in ipairs({done}) do w.completed[q] = true end
	for _, e in ipairs({log}) do
		local lines = {{}}
		for i, l in ipairs(e[3] or {{}}) do lines[i] = {{ fulfilled = l[1], required = l[2], type = l[3] }} end
		w.onQuest(e[1], lines, e[2])
	end
	for _, it in ipairs({items}) do w.items[it[1]] = it[2] end
	{wander}
	local map, x, y
	{place}
	w.map, w.x, w.y = map, x, y
	local mm = w.maps[map]
	ZONEMAP = map
	w.zone, w.subzone = mm and mm.name and mm.name ~= "" and mm.name or ("Map " .. tostring(map)), ""
end
"#,
		level = start.2,
		xp = snap["xp"],
		xp_max = snap["xpMax"],
		done = lua(&json!(done)),
		log = lua(&json!(log)),
		items = lua(&snap["items"]),
	);
	let guide = match (open, snap["guide"].as_str()) {
		(Open::Own, Some(g)) => Box::leak(g.to_string().into_boxed_str()),
		(Open::Suggest, _) => SUGGEST,
		(Open::Wander, _) => WANDER,
		_ => LOGIN,
	};
	let mut s = Scene::new(c.1, c.2, c.3, start.2, guide);
	s.returning = true;
	s.first_install = std::env::var("SCENARIO_ACCOUNT").map_or(true, |v| v != "old");
	s.world = world;
	s.seconds = SECONDS;
	s.stop_level = start.2 + SPAN;
	s.opts = format!("known = {}, bound = RETURN_BOUND, wander = WANDER,", lua(&snap["known"]));
	if !wander.is_empty() {
		s.lua = WANDER_COUNT.to_string();
	}
	(s, dropped, held)
}

fn num(v: &Value, k: &str) -> f64 {
	v[k].as_f64().unwrap_or(0.0)
}

/// Every start on every seed, the guide's order (D) and Fastest XP (F), one JSON line a run in $SCENARIO_OUT.
#[test]
#[ignore = "campaign"]
fn returning() {
	let only = std::env::var("SCENARIO_ONLY").unwrap_or_default();
	let (lo, hi) = {
		let v = std::env::var("SCENARIO_SEEDS").unwrap_or_else(|_| "0-2".into());
		let (a, b) = v.split_once('-').unwrap_or((&v, &v));
		(a.parse::<u64>().unwrap(), b.parse::<u64>().unwrap())
	};
	let place = match std::env::var("SCENARIO_PLACE").as_deref() {
		Ok("left") => Place::Left,
		Ok("wander") => Place::Wander,
		_ => Place::City,
	};
	let arms = std::env::var("SCENARIO_ARMS").unwrap_or_else(|_| "D,F".into());
	let out = std::env::var("SCENARIO_OUT").ok();
	let open = match std::env::var("SCENARIO_OPEN").as_deref() {
		Ok("own") => Open::Own,
		Ok("suggest") => Open::Suggest,
		Ok("wander") => Open::Wander,
		_ => Open::Login,
	};
	let open_name = match open {
		Open::Own => "own",
		Open::Suggest => "suggest",
		Open::Login => "login",
		Open::Wander => "wander",
	};
	for start in STARTS.iter().filter(|s| only.is_empty() || s.0.contains(&only)) {
		let snapshot = snapshot(start);
		let snap = &snapshot["snap"];
		let reference = num(&snapshot, "ref");
		for seed in lo..=hi {
			let (s, dropped, held) = scene(start, snap, seed, place, open);
			for arm in arms.split(',').map(str::trim) {
				let m = play(&if arm == "F" { s.clone().with(FASTEST) } else { s.clone() });
				let secs = num(&m, "seconds");
				eprintln!(
					"{:<17} seed {seed} {} {arm}: {:>6.0}s against {:>6.0}s ({:.2}), lv{}, {} dropped, {} held, first guide {} step {}, first arrow {}, back {:.0}s, {} passes, {} reversals, stuck {}, wander {}",
					start.0,
					place.name(),
					secs,
					reference,
					secs / reference.max(1.0),
					m["level"],
					dropped.len(),
					held.len(),
					m["guide0"],
					m["step0"],
					m["arrow0"],
					num(&m, "back"),
					num(&m, "passes"),
					num(&m, "reversals"),
					!m["stuck"].is_null(),
					m["wander"],
				);
				if let Some(path) = &out {
					use std::io::Write;
					let mut row = m.clone();
					if let Some(o) = row.as_object_mut() {
						o.remove("trace");
						o.remove("final");
						o.remove("quests");
						o.remove("questLevels");
						for (k, v) in [
							("name", json!(start.0)),
							("seed", json!(seed)),
							("place", json!(place.name())),
							("arm", json!(arm)),
							("ref", json!(reference)),
							("dropped", json!(dropped)),
							("held", json!(held)),
							("open", json!(open_name)),
						] {
							o.insert(k.into(), v);
						}
					}
					let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
					writeln!(file, "{row}").unwrap();
				}
			}
		}
	}
}

/// A level 5 character that skipped some of its quests and installs HopHopQuest in Orgrimmar: the addon opens a guide by
/// itself at the login and the player follows the arrow to level 10, keeping the rules, near the time of its own run.
#[test]
fn a_returning_character_opens_the_suggested_guide_and_keeps_the_rules() {
	let start = ("orc-warrior-5", "orc-warrior-1", 5);
	let snapshot = snapshot(&start);
	let (s, dropped, held) = scene(&start, &snapshot["snap"], 1, Place::City, Open::Login);
	assert!(!dropped.is_empty(), "the seed skips quests");
	let m = play(&s.with(FASTEST));
	assert_rules("returning", &m);
	// Every flight, ride and hearth gives control back (PLAYER_CONTROL_GAINED), so the Engine picks its places again.
	assert!(num(&m, "landings") >= num(&m, "flights") + num(&m, "hearths"), "{} landings, {} flights, {} hearths", m["landings"], m["flights"], m["hearths"]);
	assert_eq!(m["level"], 10, "{held:?}");
	assert!(m["guide0"].is_string());
	let reference = num(&snapshot, "ref");
	assert!(num(&m, "seconds") < 1.5 * reference, "{} s against {reference} s of its own run", num(&m, "seconds"));
}

/// One returning run printed whole: SCENARIO_ONLY=<start> SCENARIO_SEEDS=<seed> SCENARIO_PLACE, SCENARIO_OPEN as in
/// `returning`, SCENARIO_FAST=0 for the guide's order, SCENARIO_EXPLAIN=1 for the routing report's reasons,
/// SCENARIO_TRACE=<lines> for the last lines of the trace (60 by default), SCENARIO_TRACE_CAP=<n> for the lines kept.
#[test]
#[ignore = "probe"]
fn probe_returning() {
	let only = std::env::var("SCENARIO_ONLY").unwrap_or_default();
	let start = STARTS.iter().find(|s| s.0 == only).expect("SCENARIO_ONLY names a start");
	let seed: u64 = std::env::var("SCENARIO_SEEDS").ok().and_then(|v| v.split('-').next().and_then(|n| n.parse().ok())).unwrap_or(1);
	let place = match std::env::var("SCENARIO_PLACE").as_deref() {
		Ok("left") => Place::Left,
		Ok("wander") => Place::Wander,
		_ => Place::City,
	};
	let open = match std::env::var("SCENARIO_OPEN").as_deref() {
		Ok("own") => Open::Own,
		Ok("suggest") => Open::Suggest,
		Ok("wander") => Open::Wander,
		_ => Open::Login,
	};
	let snapshot = snapshot(start);
	let (mut s, dropped, held) = scene(start, &snapshot["snap"], seed, place, open);
	s.explain = std::env::var("SCENARIO_EXPLAIN").is_ok();
	if let Ok(cap) = std::env::var("SCENARIO_TRACE_CAP") {
		// The trace keeps its last 60 lines by default: a whole run is some thousands.
		s.lua.push_str(&format!("\nTRACE_CAP = {cap}\n"));
	}
	if let Ok(secs) = std::env::var("SCENARIO_SECONDS") {
		s.seconds = secs.parse().expect("SCENARIO_SECONDS is a number");
	}
	if let Ok(lua) = std::env::var("SCENARIO_CALL") {
		// SCENARIO_CALL="<seconds>:<Lua body>": run Lua at that second, its `say` lines go to the trace.
		let (at, body) = lua.split_once(':').expect("SCENARIO_CALL is <seconds>:<Lua>");
		s.events = format!("{{ {{ at = {at}, kind = \"call\", fn = function() {body} end }} }}");
	}
	if std::env::var("SCENARIO_FAST").map_or(true, |v| v != "0") {
		s = s.with(FASTEST);
	}
	let mut m = play(&s);
	let trace = m["trace"].clone();
	eprintln!("dropped {dropped:?} held {held:?} ref {}", num(&snapshot, "ref"));
	if let Some(o) = m.as_object_mut() {
		o.remove("trace");
		o.remove("final");
		o.remove("quests");
		o.remove("questLevels");
	}
	if let Some(t) = trace.as_array() {
		for l in t.iter().rev().take(std::env::var("SCENARIO_TRACE").ok().and_then(|v| v.parse().ok()).unwrap_or(60)).rev() {
			eprintln!("  trace: {}", l.as_str().unwrap_or(""));
		}
	}
	eprintln!("{}", serde_json::to_string_pretty(&m).unwrap().chars().take(8000).collect::<String>());
}
