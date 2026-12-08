//! Sims on real data: the golden Codex slice (rust/tests/golden/codex/expected/codex) cut from a public data build of
//! Durotar, the Barrens, Orgrimmar, Elwynn Forest and Stormwind, with its real quests, NPCs and spawns, and the shipped
//! guides. The scenario kit's made-up quests could not show a fault of the data (a holiday quest's giver counted as
//! open all year); these runs read what the game holds.
//!
//! The oracle is the data, not the addon: the world slice's quests.json (rust/tests/golden/world/root/data/forever)
//! marks each holiday or world event quest with `event`, and the Codex's NPCs carry their faction and spawns. The rules
//! are those of place_faults: Next stop counts only quests the character can take from a giver who is there, and picks
//! another place only for 1.5 times the XP a minute, never across the sea while near work pays nearly as much.

use super::engine_scenarios;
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
	run_with(c, &["stub_world.lua"], script)
}

/// `run` with other stubs after the world's (the instruction clock of tests/lua/profile.lua: "profile.lua").
pub(crate) fn run_with(c: &Char, stubs: &[&'static str], script: &str) -> Vec<Value> {
	let codex = codex();
	let dir = forge_addontest::run::addons_dir();
	let guides = if c.faction == "Horde" { "HopHopQuest_Guides_Horde" } else { "HopHopQuest_Guides_Alliance" };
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
		stubs: stubs.to_vec(),
		before,
		addons: vec![Addon::name("HopHopQuest"), Addon::dir("HopHopQuest_Guides", dir.join("HopHopQuest_Guides")), Addon::dir(guides, dir.join(guides))],
		login: true,
		script: format!("HopHopQuest.Codex.Load(); stub.advance(1)\n{script}"),
		..Default::default()
	})
}

/// Next stop's places for the character, and its ranking of them as NSC.Look ranks them (UI/NextStopCard.lua: the
/// plan the player is on, the open guide's zone), for a softcore and a Hardcore character. Each place holds its
/// quests with their level and giver.
const PLACES: &str = r#"
local Places, NS, NSC = HopHopQuest.NextStop.Places, HopHopQuest.NextStop, HopHopQuest.UI.NextStopCard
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
		qs[#qs + 1] = { id = q.id, level = q.level or 0, npc = q.giver and q.giver.npc or false }
	end
	local stops = {}
	for _, q in ipairs(p.stops or {}) do stops[#stops + 1] = q.id end
	out[#out + 1] = { id = tostring(p.id), map = p.map or 0, kind = p.kind, quests = qs, stops = p.stops and stops or false }
end
local function rank(hardcore)
	local r = NS.Rank({ level = HopHopQuest.Lookup.PlayerInfo().level, hardcore = hardcore, group = 1, dungeons = "skip", here = here,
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

/// The data's answer to "can this character take quest `id` from npc `npc` now": None, or the fault. A holiday quest
/// (the world slice's `event`), a giver of the other side or a giver with no spawn in the Codex is a fault. With no
/// npc (`npc` not a number), the quest's own Codex givers are judged.
pub(crate) struct Oracle {
	pub events: BTreeSet<u64>,
	pub codex: Value,
}

impl Oracle {
	pub fn new() -> Oracle {
		Oracle { events: event_quests(), codex: codex() }
	}

	pub fn quest_fault(&self, faction: &str, id: u64, npc: &Value) -> Option<String> {
		if self.events.contains(&id) {
			return Some(format!("holiday quest {id} (giver {npc})"));
		}
		let Some(npc) = npc.as_u64() else { return self.start_fault(faction, id) };
		self.npc_fault(faction, npc, true).map(|f| format!("quest {id} from npc {npc}, {f}"))
	}

	/// Why npc `id` cannot give this character a quest, or None: a giver of the other side, or (with `spawns`) one with
	/// no spawn. An NPC outside the slice is not judged.
	fn npc_fault(&self, faction: &str, id: u64, spawns: bool) -> Option<String> {
		let n = &self.codex["npcs"][id.to_string()];
		if n.is_null() {
			return None;
		}
		let side = n["faction"].as_str().unwrap_or("");
		if !side.is_empty() && !side.contains(&faction[..1]) {
			return Some(format!("of side {side}"));
		}
		(spawns && n["spawns"].as_array().map_or(0, Vec::len) == 0).then(|| "who has no spawn".to_string())
	}

	/// A quest with no giver named (a guide's own quest): it starts at an object or an item, or at one of its Codex
	/// givers of this character's side. The spawns are not judged: the slice cuts the spawns outside its five zones,
	/// and a guide's quest can start in another (the Barrens guide's Sample for Helbrim starts in Undercity).
	fn start_fault(&self, faction: &str, id: u64) -> Option<String> {
		let start = &self.codex["quests"][id.to_string()]["start"];
		let any = |k: &str| start[k].as_array().is_some_and(|a| !a.is_empty());
		let npcs: Vec<u64> = start["npc"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect();
		if any("object") || any("item") || npcs.iter().any(|n| self.npc_fault(faction, *n, false).is_none()) {
			return None;
		}
		Some(format!("quest {id}, whose givers {npcs:?} this character cannot take it from"))
	}

	/// The continent of map `map` (its frame's `c`).
	pub fn continent(&self, map: u64) -> Option<u64> {
		self.codex["frames"][map.to_string()]["c"].as_u64()
	}
}

/// The faults of Next stop's places and its picks for `c`, and how many quests it counted.
/// - A place counts a holiday quest, a quest whose giver the character's side cannot talk to, or a giver with no spawn.
/// - A pick away from the plan pays less than MARGIN times staying.
/// - A pick on another continent while a place on the character's own pays a MARGIN share of it.
/// - A Hardcore pick has no quest of the character's level or up to 2 above.
fn place_faults(c: &Char, o: &Oracle) -> (usize, Vec<String>) {
	let out = run(c, PLACES).remove(0);
	assert_eq!(out["ready"], json!(true), "the scan finished");
	let who = format!("{} level {}", c.race, c.level);
	let continent = |map: u64| o.continent(map);
	let places: Vec<Value> = out["places"].as_array().cloned().unwrap_or_default();
	let place = |id: &str| places.iter().find(|p| p["id"] == id);
	let mut faults = Vec::new();
	let mut counted = 0;
	for p in &places {
		// The quests a place counts are the quests on the stops of its trip (the routing review of 2026-12-02, finding 7):
		// the card's "N quests" never counts a quest that the trip does not lead to.
		if let Some(stops) = p["stops"].as_array() {
			let ids = |v: &[Value]| v.iter().filter_map(|q| q["id"].as_u64().or_else(|| q.as_u64())).collect::<std::collections::BTreeSet<u64>>();
			let counts = ids(p["quests"].as_array().map(Vec::as_slice).unwrap_or(&[]));
			if counts != ids(stops) {
				faults.push(format!("{who}: place {} counts {} quests, its trip leads to {}", p["id"], counts.len(), ids(stops).len()));
			}
		}
		for q in p["quests"].as_array().into_iter().flatten() {
			counted += 1;
			if let Some(f) = o.quest_fault(c.faction, q["id"].as_u64().unwrap_or(0), &q["npc"]) {
				faults.push(format!("{who}: place {} counts {f}", p["id"]));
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
	let o = Oracle::new();
	assert!(o.events.len() > 5, "the oracle has the slice's holiday quests: {}", o.events.len());
	// The oracle sees a fault: Winter Veil in Orgrimmar, and Marshal McBride of Northshire for a Horde character.
	assert!(o.quest_fault("Horde", 6961, &json!(13418)).is_some() && o.quest_fault("Horde", 7, &json!(197)).is_some());
	assert_eq!(o.quest_fault("Alliance", 7, &json!(197)), None);
	let (mut counted, mut faults) = (0, Vec::new());
	for c in CHARS {
		let (n, f) = place_faults(c, &o);
		counted += n;
		faults.extend(f);
	}
	assert!(counted > 50, "Next stop counted quests at all: {counted}");
	assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

/// Every place Next stop put on a card or took by itself in an evening (NSC.Model builds both), with its quests and
/// givers, the rate and the rate of staying. In EXTRA, which the scene's metrics carry back as `extra`.
const PICKS: &str = r#"
EXTRA = { picks = {}, why = {} }
local NSC = HopHopQuest.UI.NextStopCard
local Log = HopHopQuest.NextStopLog
local look = Log.Look
Log.Look = function(why, ctx, shown)
	local k = (tostring(why):gsub("%d+", "N"))
	EXTRA.why[k] = (EXTRA.why[k] or 0) + 1
	-- A look that stopped at "the guide has work here" while the open guide is outgrown (Engine.Outgrown).
	local E = HopHopQuest.Engine
	local g = E.GetGuide()
	if tostring(why):find("the guide has work here", 1, true) and g and E.Outgrown(g, HopHopQuest.Compat.GetPlayerInfo()) then
		EXTRA.quietOutgrown = (EXTRA.quietOutgrown or 0) + 1
		EXTRA.outgrownGuide = g.id
	end
	return look(why, ctx, shown)
end
local model = NSC.Model
NSC.Model = function(e, stay)
	local qs = {}
	for _, q in ipairs(e.place.quests or {}) do qs[#qs + 1] = { id = q.id or 0, npc = q.giver and q.giver.npc or false } end
	EXTRA.picks[#EXTRA.picks + 1] = { place = tostring(e.place.id), kind = e.place.kind, map = e.place.map or 0, rate = e.rate,
		stay = stay and stay.rate or false, reason = e.reason, level = stub.world.level, quests = qs }
	return model(e, stay)
end
"#;

/// The scenario kit's frames (tests/lua/scenario.lua SCN.sample) after every tick of the arrow player, on the map the
/// player is on, each checked by its rules as it comes (tests/lua/scenario_rules.lua): the promises of the made-up
/// evenings, kept on real data. A second of an event (a death, a walk away, an AFK) is the player's own, as a fight or a
/// walk of SCN.play's is. The work done in a tick is S.closed, as SCN.play keeps it. EXTRA.broke holds what the rules
/// found.
const FLOW: &str = r#"
local S, frames = { closed = {}, skipped = {} }, {}
local step, broke = SCN.checker(S)
ARROW = ARROW or {}
local FR = HopHopQuest.MapFrames.era
-- What the arrow player's work changed since the last tick, as SCN.play records it (S.closed): a quest accepted,
-- advanced, made ready or handed in, at its id; any progress or goal checked off, at "work".
local C, E = HopHopQuest.Compat, HopHopQuest.Engine
local lastSig, lastGoals = {}, nil
local function worked(now)
	local sig = {}
	for q in pairs(stub.world.log) do
		local n = 0
		for _, o in ipairs(C.GetQuestObjectives(q) or {}) do n = n + (o.numFulfilled or 0) end
		sig[q] = { n = n, ready = C.IsQuestReadyForTurnIn(q) and true or false }
	end
	for q, v in pairs(sig) do
		local was = lastSig[q]
		-- The arrow player works one goal (an objective) at a time: its progress ends that line's work.
		if not was or was.ready ~= v.ready or was.n ~= v.n then S.closed[q] = now end
		if not was or was.n ~= v.n or was.ready ~= v.ready then S.closed.work = now end
	end
	for q in pairs(lastSig) do
		if not sig[q] then S.closed[q], S.closed.work = now, now end
	end
	lastSig = sig
	local i, done = E.GetStepIndex(), 0
	for _, g in ipairs(i and E.GetStepView(i).goals or {}) do
		if g.status == "done" then done = done + 1 end
	end
	local key = tostring(i) .. ":" .. done
	if key ~= lastGoals then lastGoals, S.closed.work = key, now end
end
ARROW.onTick = function(now, bucket)
	worked(now)
	local fr = FR[stub.world.map]
	if fr then SCN.config({ map = stub.world.map, sx = math.abs(fr.left - fr.right) / 100, sy = math.abs(fr.top - fr.bottom) / 100 }) end
	S.now, S.dead = now, DEAD
	S.wander = bucket and bucket:find("^event%.") and true or nil
	-- The player takes advice, as one who turned Autopilot on does: the Next stop card's Go a few seconds after it shows
	-- (a Hardcore character gets the card in place of the trip by itself).
	local CT = HopHopQuest.UI.ClassToast
	local cur = CT.current
	if cur and cur.kind == "nextstop" and cur.act then
		S.cardAt = S.cardAt or now
		if now - S.cardAt >= 3 then
			S.cardAt = nil
			cur.act.run()
			EXTRA.pressed = (EXTRA.pressed or 0) + 1
		end
	else
		S.cardAt = nil
	end
	-- The same player takes the banner's Jump to the guide for the level (an outlevelled guide), a few seconds after it
	-- shows; a Jump that first asks about the quests left behind takes a second press.
	local GF = HopHopQuest.UI.GuideFrame
	if GF.BannerNotice() == "outlevel" then
		S.outlevelAt = S.outlevelAt or now
		if now - S.outlevelAt >= 3 then
			S.outlevelAt = nil
			GF.TakeBanner()
			EXTRA.jumped = (EXTRA.jumped or 0) + 1
		end
	else
		S.outlevelAt = nil
	end
	local f = SCN.sample(S)
	frames[#frames + 1] = f
	step(f)
end
EXTRA.finish = function()
	EXTRA.broke = {}
	for _, v in ipairs(broke) do
		EXTRA.broke[#EXTRA.broke + 1] = ("t=%d %s: %s"):format(v.t, v.rule, v.msg)
	end
	EXTRA.frames = #frames
end
"#;

/// The slice's edge. The arrow player pays a quest the Codex slice does not hold by the open guide's level for it
/// (tests/lua/arrow_player.lua, ARROW.reward), as the game's Codex holds every quest. The Codex here answers for the
/// same quests with that level and reward, from the open guide or any listed guide, so Next stop weighs the work the
/// player is paid for (the Durotar guide's Tirisfal Glades, and the Silverpine Forest guide).
const SLICE_EDGE: &str = r#"
local Cx, E, G = HopHopQuest.Codex, HopHopQuest.Engine, HopHopQuest.Guides
local quest, levels = Cx.Quest, setmetatable({}, { __mode = "k" })
local function levelIn(g, id)
	local map = levels[g]
	if not map then
		map = {}
		for _, step in ipairs(g.steps or {}) do
			for _, goal in ipairs(type(step.goals) == "table" and step.goals or {}) do
				local l = goal.quest and tonumber(goal.qlvl)
				if l and l > 0 and not map[goal.quest] then map[goal.quest] = l end
			end
		end
		levels[g] = map
	end
	return map[id]
end
Cx.Quest = function(id)
	local rec = quest(id)
	id = tonumber(id)
	if rec ~= nil or not id then return rec end
	-- Before the arrow player loads (the addon's own start), the slice answers alone.
	local reward = ARROW and ARROW.reward
	if not reward then return nil end
	-- The open guide's level for the quest first, then any listed guide's (a guide Next stop weighs to go on with).
	local g = E.GetGuide()
	g = g and G.Get(g.id) or g
	local lv = g and levelIn(g, id)
	for _, h in ipairs(lv and {} or G.List()) do
		local other = h.id and G.Get(h.id)
		lv = other and levelIn(other, id)
		if lv then break end
	end
	return lv and { id = id, level = lv, xp = reward(lv) } or nil
end
"#;

/// An evening on the real slice: the arrow player plays the shipped guide from the start with the whole addon and the
/// golden Codex, through deaths, walks away and abandoned quests, for each mode.
fn evening(c: &(&'static str, &'static str, &'static str, &'static str, u32, &'static str), seed: u64, mode: &str, kinds: &[&str]) -> Value {
	evening_camps(c, seed, mode, kinds, false)
}

/// An evening as `evening`, with `camps`: the sim prices kills by camp size (the camp model, docs/SIM-TIME.md).
fn evening_camps(c: &(&'static str, &'static str, &'static str, &'static str, u32, &'static str), seed: u64, mode: &str, kinds: &[&str], camps: bool) -> Value {
	let secs = forge_addontest::scenario::scale(3600);
	let mut s = engine_scenarios::seeded(c, seed, secs, kinds);
	// Without `camps` every camp is typical. With the camp model, Autopilot prices work by camp size (Own.workSecs) and
	// passes the Barrens evenings (a_barrens_evening_with_camp_sizes_...), but Durotar tauren 16 seed 3 reads 0.78:
	// the same choices, a kill block 55 s longer, and a seeded abandon then takes another quest before the evening's
	// last level event ends the run. The full runs from level 1 to 60 are the measure of the camp model.
	if !camps {
		s.opts.push_str("campModel = false,");
	}
	s.codex = Some(PACK.with(|p| p.stub_lua.clone()));
	s.lua = format!("{PICKS}\n{SLICE_EDGE}\n{}\n{FLOW}", forge_addontest::scenario::SCENARIO.as_str());
	match mode {
		"autopilot" => s.settings.extend_from_slice(engine_scenarios::FASTEST),
		"hardcore" => {
			s.settings.extend_from_slice(engine_scenarios::FASTEST);
			s.hardcore = true;
		}
		_ => {}
	}
	engine_scenarios::play(&s)
}

/// The faults of an evening: a pick the data says the character cannot take, a pick away that pays under the bar, an
/// outgrown guide that keeps Next stop quiet, a stuck player or a broken rule of the arrow player.
fn evening_faults(name: &str, faction: &str, mode: &str, m: &Value, o: &Oracle) -> Vec<String> {
	let who = format!("{name} {mode}");
	let mut faults = Vec::new();
	for p in m["extra"]["picks"].as_array().into_iter().flatten() {
		for q in p["quests"].as_array().into_iter().flatten() {
			if let Some(f) = o.quest_fault(faction, q["id"].as_u64().unwrap_or(0), &q["npc"]) {
				faults.push(format!("{who}: level {} pick {} counts {f}", p["level"], p["place"]));
			}
		}
		let (rate, stay) = (p["rate"].as_f64().unwrap_or(0.0), p["stay"].as_f64());
		if p["reason"] == "leave" && stay.is_some_and(|st| rate < st * MARGIN - 1e-9) {
			faults.push(format!("{who}: level {} pick {} pays {rate:.3} a minute, under {MARGIN} times staying ({stay:?})", p["level"], p["place"]));
		}
	}
	// Next stop is how an outgrown guide hands over (NSC.SwitchTo): a near arrow of an outgrown guide is no work to stay for.
	if let Some(n) = m["extra"]["quietOutgrown"].as_u64() {
		faults.push(format!("{who}: {n} looks of Next stop stopped at \"the guide has work here\" in the outgrown guide {}", m["extra"]["outgrownGuide"]));
	}
	for b in m["extra"]["broke"].as_array().into_iter().flatten() {
		faults.push(format!("{who}: {}", b.as_str().unwrap_or("")));
	}
	if !m["stuck"].is_null() {
		faults.push(format!("{who}: stuck: {}", m["stuck"]));
	}
	for b in m["breaks"].as_array().into_iter().flatten() {
		faults.push(format!("{who}: {b}"));
	}
	faults
}

/// The starts of the slice (engine_scenarios::CHARS: Durotar for an Orc and a Troll, Elwynn Forest for a Human, the
/// Barrens at 12), and two characters who outgrew the guide they open, so Next stop has somewhere else to send them.
const EVENING_CHARS: &[(&str, &str, &str, &str, u32, &str)] = &[
	("orc-warrior-1", "Horde", "Orc", "WARRIOR", 1, "forever/horde/orc/01-durotar"),
	("troll-priest-1", "Horde", "Troll", "PRIEST", 1, "forever/horde/troll/01-durotar"),
	("human-paladin-1", "Alliance", "Human", "PALADIN", 1, "forever/alliance/human/01-elwynn-forest"),
	("orc-shaman-12", "Horde", "Orc", "SHAMAN", 12, "forever/horde/02-the-barrens"),
	("tauren-warrior-16-durotar", "Horde", "Tauren", "WARRIOR", 16, "forever/horde/orc/01-durotar"),
	("human-rogue-15-elwynn", "Alliance", "Human", "ROGUE", 15, "forever/alliance/human/01-elwynn-forest"),
];

/// What happens in an evening: deaths, walks away, time away from the keyboard, abandoned quests, level jumps.
const EVENING_KINDS: &[&str] = &["die", "wander", "afk", "abandon", "level", "level"];

/// The player's own acts: a new zone (the guide is placed again), a look at the next or the previous step, and a death
/// and a walk away between them, as in the user's Desolace report of 2026-12-05.
const CLICK_KINDS: &[&str] = &["zone", "zone", "next", "prev", "die", "wander"];

/// Autopilot, Hardcore or not, makes at least this share of the plain guide's progress a minute in the same evening:
/// the XP from the route (the XP of a level jump left out) plus the quest XP it added to the log (`progressXpPerMin`,
/// work done for a hand-in after the evening ends counts). Below 1:
/// one choice sends a run down another path, so an evening can lose a little (docs/BENCH.md, "Read the table").
const SCORE: f64 = 0.85;

#[test]
fn evenings_on_real_data_pick_only_what_the_character_can_take_and_never_stick() {
	let o = Oracle::new();
	let mut hunt = forge_addontest::scenario::Hunt::default();
	for seed in forge_addontest::scenario::seeds(3) {
		for c in EVENING_CHARS {
			// SCENARIO_ONLY=text plays only the starts whose name holds the text (SCENARIO_ONLY=rogue).
			if std::env::var("SCENARIO_ONLY").is_ok_and(|only| !c.0.contains(only.trim())) {
				continue;
			}
			let mut plain = 0.0;
			for mode in ["guide", "autopilot", "hardcore"] {
				let m = evening(c, seed as u64, mode, EVENING_KINDS);
				let rate = m["progressXpPerMin"].as_f64().unwrap_or(0.0);
				let mut faults = evening_faults(c.0, c.1, mode, &m, &o);
				if mode == "guide" {
					plain = rate;
				} else if rate < plain * SCORE {
					faults.push(format!("{} {mode}: {rate:.0} XP a minute of progress, under {SCORE} times the plain guide's {plain:.0}", c.0));
				}
				eprintln!(
					"{} {mode} seed {seed}: level {} -> {}, {rate:.0} XP a minute, {} yd, {} picks, looks {}",
					c.0,
					m["level0"],
					m["level"],
					m["yards"],
					m["extra"]["picks"].as_array().map_or(0, Vec::len),
					m["extra"]["why"]
				);
				hunt.seed(&format!("{} {mode} seed {seed}", c.0), &faults);
			}
		}
	}
	hunt.finish();
}

/// A Barrens evening with kills priced by camp size: Autopilot makes at least SCORE of the plain guide's progress. The
/// arrow priced side work at 15 s a kill in any camp and counted guide work it took early as free, so it took 12 Raptor
/// Heads (Raptor Thieves, 869) at a camp of 2 spawns near the Crossroads and made half the guide's progress. One work
/// price for every planner (Own.workSecs, tests/one-work-price.test.js) asks the camp model.
#[test]
fn a_barrens_evening_with_camp_sizes_keeps_autopilot_near_the_guide() {
	let o = Oracle::new();
	let c = EVENING_CHARS.iter().find(|c| c.0 == "orc-shaman-12").unwrap();
	let plain = evening_camps(c, 1, "guide", EVENING_KINDS, true);
	let auto = evening_camps(c, 1, "autopilot", EVENING_KINDS, true);
	let (p, a) = (plain["progressXpPerMin"].as_f64().unwrap_or(0.0), auto["progressXpPerMin"].as_f64().unwrap_or(0.0));
	let faults = evening_faults(c.0, c.1, "autopilot", &auto, &o);
	assert!(faults.is_empty(), "{}", faults.join("\n"));
	assert!(a >= SCORE * p, "Autopilot {a:.0} XP a minute of progress against the plain guide's {p:.0}");
}

/// Evenings with a new zone every few minutes and the player's Next and Prev: on the real guides and data, the arrow does
/// not turn back and forth (at most one reversal), no rule breaks, the player never sticks, and Autopilot earns what
/// it earns in a calm evening (the same bar as `evenings_on_real_data_...`). One seed in CI (3 minutes); SCENARIO_SEEDS plays more.
#[test]
fn evenings_with_new_zones_and_step_looks_keep_the_arrow_steady() {
	let mut hunt = forge_addontest::scenario::Hunt::default();
	let o = Oracle::new();
	for seed in forge_addontest::scenario::seeds(1) {
		for c in EVENING_CHARS {
			if std::env::var("SCENARIO_ONLY").is_ok_and(|only| !c.0.contains(only.trim())) {
				continue;
			}
			let mut plain = 0.0;
			for mode in ["guide", "autopilot"] {
				let m = evening(c, seed as u64, mode, CLICK_KINDS);
				let rate = m["progressXpPerMin"].as_f64().unwrap_or(0.0);
				let mut faults = evening_faults(c.0, c.1, mode, &m, &o);
				if m["reversals"].as_f64().unwrap_or(0.0) > 1.0 {
					faults.push(format!("{} {mode}: {} arrow reversals {:?}", c.0, m["reversals"], m["reversalLog"]));
				}
				if mode == "guide" {
					plain = rate;
				} else if rate < plain * SCORE {
					faults.push(format!("{} {mode}: {rate:.0} XP a minute of progress, under {SCORE} times the plain guide's {plain:.0}", c.0));
				}
				eprintln!("{} {mode} seed {seed}: {rate:.0} XP a minute, {} reversals, {} step looks", c.0, m["reversals"], m["stepLooks"]);
				hunt.seed(&format!("{} {mode} seed {seed}", c.0), &faults);
			}
		}
	}
	hunt.finish();
}
