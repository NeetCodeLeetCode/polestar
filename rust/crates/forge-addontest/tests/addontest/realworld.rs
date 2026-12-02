//! Sims on real data: the golden Codex slice (rust/tests/golden/codex/expected/codex) cut from a public data build of
//! Durotar, the Barrens, Orgrimmar, Elwynn Forest and Stormwind, with its real quests, NPCs and spawns, and the shipped
//! guides. The scenario kit's made-up quests could not show a fault of the data (a holiday quest's giver counted as
//! open all year); these runs read what the game holds.
//!
//! The oracle is the data, not the addon: the world slice's quests.json (rust/tests/golden/world/root/data/forever)
//! marks each holiday or world event quest with `event`, and the Codex's NPCs carry their faction. The rules:
//! - Next stop never counts a holiday quest, nor a quest whose giver the character's side cannot talk to.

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
		if q.get("xp").map_or(true, Value::is_null) && xp > 0 {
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

/// Every quest Next stop counts in its places, with the place, the giver and the giver's side.
const PLACES: &str = r#"
local Places = Polestar.NextStop.Places
Places.Reset()
Places.Scan()
for _ = 1, 400 do
	if Places.Ready() then break end
	stub.advance(0.05)
end
local places = Places.Build() or {}
local out = {}
for _, p in ipairs(places) do
	for _, q in ipairs(p.quests or {}) do
		local npc = q.giver and q.giver.npc and Polestar.Codex.Npc(q.giver.npc)
		out[#out + 1] = { place = tostring(p.id), quest = q.id, npc = q.giver and q.giver.npc or false, side = npc and npc.faction or false }
	end
end
emit({ ready = Places.Ready(), quests = out })
"#;

/// The faults of Next stop's places for `c`: a holiday quest, or a giver of the other side.
fn place_faults(c: &Char, events: &BTreeSet<u64>) -> (usize, Vec<String>) {
	let out = run(c, PLACES).remove(0);
	assert_eq!(out["ready"], json!(true), "the scan finished");
	let own = if c.faction == "Horde" { "H" } else { "A" };
	let quests = out["quests"].as_array().cloned().unwrap_or_default();
	let mut faults = Vec::new();
	for q in &quests {
		let id = q["quest"].as_u64().unwrap_or(0);
		if events.contains(&id) {
			faults.push(format!("{} level {}: place {} counts holiday quest {id} (giver {})", c.race, c.level, q["place"], q["npc"]));
		}
		if let Some(side) = q["side"].as_str() {
			if !side.contains(own) && !side.is_empty() {
				faults.push(format!("{} level {}: place {} counts quest {id} from npc {} of side {side}", c.race, c.level, q["place"], q["npc"]));
			}
		}
	}
	(quests.len(), faults)
}

const CHARS: &[Char] = &[
	Char { faction: "Horde", race: "Orc", class: "WARRIOR", level: 6, at: (1411, 52.0, 43.0) },
	Char { faction: "Horde", race: "Troll", class: "PRIEST", level: 10, at: (1454, 50.0, 50.0) },
	Char { faction: "Horde", race: "Orc", class: "SHAMAN", level: 14, at: (1413, 51.6, 30.5) },
	Char { faction: "Horde", race: "Tauren", class: "DRUID", level: 20, at: (1413, 51.6, 30.5) },
	Char { faction: "Alliance", race: "Human", class: "PALADIN", level: 6, at: (1429, 42.0, 65.0) },
	Char { faction: "Alliance", race: "Human", class: "MAGE", level: 10, at: (1453, 50.0, 50.0) },
	Char { faction: "Alliance", race: "Dwarf", class: "HUNTER", level: 14, at: (1429, 42.0, 65.0) },
];

// Before the holiday flag: Next stop counted the Winter Veil and Children's Week quests of Orgrimmar and Stormwind
// (and a live report: the Midsummer Festival Talespinner, who is in Orgrimmar only while the festival runs).
#[test]
fn next_stop_counts_no_holiday_quest_and_no_giver_of_the_other_side_on_real_data() {
	let events = event_quests();
	assert!(events.len() > 5, "the oracle has the slice's holiday quests: {}", events.len());
	let (mut counted, mut faults) = (0, Vec::new());
	for c in CHARS {
		let (n, f) = place_faults(c, &events);
		counted += n;
		faults.extend(f);
	}
	assert!(counted > 50, "Next stop counted quests at all: {counted}");
	assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}
