//! Sims on real data: the golden Codex slice (rust/tests/golden/codex/expected/codex) cut from a public data build of
//! Durotar, the Barrens, Orgrimmar, Elwynn Forest and Stormwind, with its real quests, NPCs and spawns, and the shipped
//! guides. The scenario kit's made-up quests could not show a fault of the data (a holiday quest's giver counted as
//! open all year); these runs read what the game holds.
//!
//! The oracle is the data, not the addon: the world slice's quests.json (rust/tests/golden/world/root/data/forever)
//! marks each holiday or world event quest with `event`, and the Codex's NPCs carry their faction and spawns. The rules
//! are those of place_faults: Next stop counts only quests the character can take from a giver who is there, and picks
//! another place only for 1.5 times the XP a minute, never across the sea while near work pays nearly as much.

use forge_addontest::codex::{write_codex_pack, CodexOpts, CodexPack};
use forge_addontest::run::root;
use forge_addontest::{emitted, Addon, RunAddon};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::io::Read;
use std::path::{Path, PathBuf};

fn golden() -> PathBuf {
	root().join("rust/tests/golden")
}

/// A JSON file, or its `.gz` beside it.
fn read_json(path: &Path) -> Value {
	if path.exists() {
		return serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
	}
	let gz = PathBuf::from(format!("{}.gz", path.display()));
	let mut s = String::new();
	flate2::read::GzDecoder::new(std::fs::File::open(&gz).unwrap_or_else(|e| panic!("{}: {e}", gz.display()))).read_to_string(&mut s).unwrap();
	serde_json::from_str(&s).unwrap()
}

/// The golden Codex as one object, as write_codex_pack takes it.
pub(crate) fn codex() -> Value {
	let dir = golden().join("codex/expected/codex");
	let mut out = json!({});
	for part in ["quests", "npcs", "objects", "items", "zones", "frames", "factions", "instances", "spells", "professions", "meta"] {
		out[part] = read_json(&dir.join(format!("{part}.json")));
	}
	fill_xp(&mut out["quests"]);
	out
}

/// The golden Codex records no quest XP, and Next stop counts only quests that pay. Each quest gets the QuestXP table's
/// reward for its level at tier 5, the tier most quests of the slice's levels pay (rust/tests/golden/world/root/data/
/// sources/wago/1.15.9.70003/QuestXP.csv).
fn fill_xp(quests: &mut Value) {
	let csv = std::fs::read_to_string(golden().join("world/root/data/sources/wago/1.15.9.70003/QuestXP.csv")).unwrap();
	let rows: std::collections::BTreeMap<u64, u64> = csv
		.lines()
		.skip(1)
		.filter_map(|l| {
			let c: Vec<&str> = l.split(',').collect();
			Some((c.first()?.parse().ok()?, c.get(6)?.parse().ok()?))
		})
		.collect();
	for q in quests.as_object_mut().unwrap().values_mut() {
		let xp = q["level"].as_u64().and_then(|l| rows.get(&l)).copied().unwrap_or(0);
		if q.get("xp").is_none_or(Value::is_null) && xp > 0 {
			q["xp"] = json!(xp);
		}
	}
}

thread_local! {
	static PACK: CodexPack = write_codex_pack(&codex(), &CodexOpts::default());
}

/// The holiday and world event quests of the slice (quests.json `event`): the oracle.
pub(crate) fn event_quests() -> BTreeSet<u64> {
	let q = read_json(&golden().join("world/root/data/forever/quests.json"));
	q.as_object().unwrap().iter().filter(|(_, v)| v["event"].as_bool().unwrap_or(false) || v["event"].as_u64().unwrap_or(0) > 0).filter_map(|(k, _)| k.parse().ok()).collect()
}

/// The maps of the slice, with the bounds of their frames, as stub_world draws them.
fn maps_lua(codex: &Value) -> String {
	let mut frames: Vec<(&String, &Value)> = codex["frames"].as_object().unwrap().iter().collect();
	frames.sort_by_key(|(id, _)| id.parse::<u64>().unwrap_or(u64::MAX));
	frames
		.into_iter()
		.map(|(id, f)| {
			format!(
				"w.addMap({id}, {{ name = {}, c = {}, left = {}, right = {}, top = {}, bottom = {} }})",
				serde_json::to_string(&codex["zones"][id.as_str()]["name"]).unwrap(),
				f["c"],
				f["left"],
				f["right"],
				f["top"],
				f["bottom"]
			)
		})
		.collect::<Vec<_>>()
		.join("\n")
}

/// A character of the slice: side, race, class, level and where it stands.
pub(crate) struct Char {
	pub faction: &'static str,
	pub race: &'static str,
	pub class: &'static str,
	pub level: u32,
	pub at: (u32, f64, f64),
}

/// Plays `script` with the whole addon, the shipped guides and the golden Codex for `c`.
pub(crate) fn run(c: &Char, script: &str) -> Vec<Value> {
	let codex = codex();
	let dir = forge_addontest::run::addons_dir();
	let guides = if c.faction == "Horde" { "Polestar_Guides_Horde" } else { "Polestar_Guides_Alliance" };
	let pack = PACK.with(|p| p.stub_lua.clone());
	let before = format!(
		"{pack}\nlocal w = stub.world\n{maps}\nw.level, w.race, w.raceName, w.faction = {level}, \"{race}\", \"{race}\", \"{faction}\"\nw.class, w.className = \"{class}\", \"{class}\"\nw.moveTo({m}, {x}, {y})",
		maps = maps_lua(&codex),
		level = c.level,
		race = c.race,
		faction = c.faction,
		class = c.class,
		m = c.at.0,
		x = c.at.1,
		y = c.at.2,
	);
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before,
		addons: vec![Addon::name("Polestar"), Addon::dir("Polestar_Guides", dir.join("Polestar_Guides")), Addon::dir(guides, dir.join(guides))],
		login: true,
		script: format!("Polestar.Codex.Load(); stub.advance(1)\n{script}"),
		..Default::default()
	})
}

/// Next stop's places for the character, and its ranking of them as NSC.Look ranks them (UI/NextStopCard.lua: the
/// plan the player is on, the open guide's zone), for a softcore and a Hardcore character. Each place holds its
/// quests with the giver, the giver's side and its spawns.
const PLACES: &str = r#"
local Places, NS, NSC = Polestar.NextStop.Places, Polestar.NextStop, Polestar.UI.NextStopCard
Places.Reset()
Places.Scan()
for _ = 1, 400 do
	if Places.Ready() then break end
	stub.advance(0.05)
end
local places, here = Places.Build()
places = places or {}
local out = {}
for _, p in ipairs(places) do
	local qs = {}
	for _, q in ipairs(p.quests or {}) do
		local npc = q.giver and q.giver.npc and Polestar.Codex.Npc(q.giver.npc)
		qs[#qs + 1] = { id = q.id, level = q.level or 0, npc = q.giver and q.giver.npc or false, side = npc and npc.faction or false,
			spawns = npc and npc.spawns and #npc.spawns or 0 }
	end
	out[#out + 1] = { id = tostring(p.id), map = p.map or 0, kind = p.kind, quests = qs }
end
local function rank(hardcore)
	local r = NS.Rank({ level = Polestar.Lookup.PlayerInfo().level, hardcore = hardcore, group = 1, dungeons = "skip", here = here,
		guideMap = NSC.GuideZone(), plan = Places.Plan() }, places)
	local ranked = {}
	for _, e in ipairs(r.ranked) do ranked[#ranked + 1] = { id = tostring(e.place.id), rate = e.rate, reason = e.reason } end
	return { top = r.top and tostring(r.top.place.id) or false, reason = r.top and r.top.reason or false,
		rate = r.top and r.top.rate or 0, stay = r.stay and r.stay.rate or false, ranked = ranked }
end
emit({ ready = Places.Ready(), places = out, soft = rank(false), hard = rank(true) })
"#;

/// The leave margin (Core/Bar.lua LEAVE): another place pays 1.5 times staying, or the player stays.
const MARGIN: f64 = 1.5;

/// The faults of Next stop's places and its picks for `c`, and how many quests it counted.
/// - A place counts a holiday quest, a quest whose giver the character's side cannot talk to, or a giver with no spawn.
/// - A pick away from the plan pays less than MARGIN times staying.
/// - A pick on another continent while a place on the character's own pays a MARGIN share of it.
/// - A Hardcore pick has no quest of the character's level or up to 2 above.
fn place_faults(c: &Char, events: &BTreeSet<u64>, codex: &Value) -> (usize, Vec<String>) {
	let out = run(c, PLACES).remove(0);
	assert_eq!(out["ready"], json!(true), "the scan finished");
	let who = format!("{} level {}", c.race, c.level);
	let own = if c.faction == "Horde" { "H" } else { "A" };
	let continent = |map: u64| codex["frames"][map.to_string()]["c"].as_u64();
	let places: Vec<Value> = out["places"].as_array().cloned().unwrap_or_default();
	let place = |id: &str| places.iter().find(|p| p["id"] == id);
	let mut faults = Vec::new();
	let mut counted = 0;
	for p in &places {
		for q in p["quests"].as_array().into_iter().flatten() {
			counted += 1;
			let (id, npc) = (q["id"].as_u64().unwrap_or(0), &q["npc"]);
			if events.contains(&id) {
				faults.push(format!("{who}: place {} counts holiday quest {id} (giver {npc})", p["id"]));
			}
			if let Some(side) = q["side"].as_str().filter(|s| !s.is_empty() && !s.contains(own)) {
				faults.push(format!("{who}: place {} counts quest {id} from npc {npc} of side {side}", p["id"]));
			}
			if q["spawns"].as_u64().unwrap_or(0) == 0 {
				faults.push(format!("{who}: place {} counts quest {id} from npc {npc}, who has no spawn", p["id"]));
			}
		}
	}
	let home = continent(c.at.0 as u64);
	for (mode, r) in [("softcore", &out["soft"]), ("Hardcore", &out["hard"])] {
		let Some(top) = r["top"].as_str() else { continue };
		let rate = r["rate"].as_f64().unwrap_or(0.0);
		if r["reason"] == "leave" && rate < r["stay"].as_f64().unwrap_or(0.0) * MARGIN - 1e-9 {
			faults.push(format!("{who} {mode}: leaves for {top} at {rate:.3} a minute, under {MARGIN} times staying ({})", r["stay"]));
		}
		let Some(tp) = place(top) else { continue };
		let far = continent(tp["map"].as_u64().unwrap_or(0));
		if far.is_some() && far != home {
			let near = r["ranked"]
				.as_array()
				.into_iter()
				.flatten()
				.find(|e| place(e["id"].as_str().unwrap_or("")).is_some_and(|p| continent(p["map"].as_u64().unwrap_or(0)) == home) && e["rate"].as_f64().unwrap_or(0.0) * MARGIN > rate);
			if let Some(e) = near {
				faults.push(format!("{who} {mode}: picks {top} on another continent at {rate:.3} a minute while {} on this one pays {}", e["id"], e["rate"]));
			}
		}
		let fits = tp["quests"].as_array().into_iter().flatten().any(|q| q["level"].as_u64().unwrap_or(99) <= c.level as u64 + 2);
		if mode == "Hardcore" && r["reason"] != "stay" && tp["kind"] != "plan" && !fits {
			faults.push(format!("{who} Hardcore: picks {top}, which has no quest up to 2 levels above"));
		}
	}
	(counted, faults)
}

const CHARS: &[Char] = &[
	Char { faction: "Horde", race: "Orc", class: "WARRIOR", level: 6, at: (1411, 52.0, 43.0) },
	Char { faction: "Horde", race: "Troll", class: "PRIEST", level: 10, at: (1454, 50.0, 50.0) },
	Char { faction: "Horde", race: "Orc", class: "SHAMAN", level: 14, at: (1413, 51.6, 30.5) },
	Char { faction: "Horde", race: "Tauren", class: "DRUID", level: 20, at: (1413, 51.6, 30.5) },
	Char { faction: "Alliance", race: "Human", class: "PALADIN", level: 6, at: (1429, 42.0, 65.0) },
	Char { faction: "Alliance", race: "Human", class: "MAGE", level: 10, at: (1453, 50.0, 50.0) },
	Char { faction: "Alliance", race: "Dwarf", class: "HUNTER", level: 14, at: (1429, 42.0, 65.0) },
	// Outgrown where they stand: Next stop has somewhere else to send them.
	Char { faction: "Horde", race: "Tauren", class: "WARRIOR", level: 22, at: (1411, 52.0, 43.0) },
	Char { faction: "Alliance", race: "Human", class: "ROGUE", level: 17, at: (1429, 42.0, 65.0) },
	Char { faction: "Alliance", race: "Gnome", class: "WARLOCK", level: 24, at: (1453, 50.0, 50.0) },
];

// Before the holiday flag: Next stop counted the Winter Veil and Children's Week quests of Orgrimmar and Stormwind
// (and a live report: the Midsummer Festival Talespinner, who is in Orgrimmar only while the festival runs).
#[test]
fn next_stop_counts_and_picks_only_what_the_character_can_take_on_real_data() {
	let (events, codex) = (event_quests(), codex());
	assert!(events.len() > 5, "the oracle has the slice's holiday quests: {}", events.len());
	let (mut counted, mut faults) = (0, Vec::new());
	for c in CHARS {
		let (n, f) = place_faults(c, &events, &codex);
		counted += n;
		faults.extend(f);
	}
	assert!(counted > 50, "Next stop counted quests at all: {counted}");
	assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}
