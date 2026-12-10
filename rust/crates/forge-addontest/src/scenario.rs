//! The scenario kit: a simulated evening of play, replayed against the real route code, with rules checked on every
//! frame (tests/lua/scenario.lua and tests/lua/scenario_rules.lua). A test builds a guide, lists timed events (a
//! fight, a death, a flight, quest progress, a setting flipped, a click on Skip) and gets back the rules that broke.
//!
//! ```ignore
//! let out = scenario::play(&scenario::on_the_way_guide(), "", r#"{ { at = 20, kind = "fight", secs = 8 } }"#, 90);
//! assert_eq!(out, Vec::<String>::new());
//! ```
//!
//! The world is the one of ui-on-the-way.rs: Elwynn is 3000 yd across and 2000 yd high, the wolves (the live step)
//! are far south and the vermin of a later step lie on the way there. To add a rule, add one `SCN.rule` to
//! tests/lua/scenario_rules.lua: every scenario checks it at once.

use crate::{emitted, Addon, RunAddon, TEST_PACK, TEST_SOURCE};

/// Lua defining the kit (`SCN`) and its rules. Run it in `script` after the guide is set and the player has logged in.
/// Read from the checkout the tests run in, not baked in when they are built.
pub static SCENARIO: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| format!("{}\n{}", read("tests/lua/scenario.lua"), read("tests/lua/scenario_rules.lua")));

fn read(rel: &str) -> String {
	let file = crate::run::root().join(rel);
	std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
}

/// Elwynn Forest with the player at the road, level 5, and the two quests of the guide below in the log.
pub const WORLD: &str = r#"
local w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.level = 5
w.zone, w.subzone = "Elwynn Forest", ""
w.moveTo(1429, 47.6, 45.1)
w.onQuest(33, { 8 }, "Wolves Across the Border")
w.onQuest(7, { { required = 10, fulfilled = 8 } }, "Kobold Camp Cleanup")
"#;

/// The wolves 800 yd south of the player (the live step), three goto steps at them, then the vermin 500 yd south of
/// the player: on the way, past the guide's next stops. `QUEST` maps a goal's "step:goal" to its quest.
pub fn on_the_way_guide() -> String {
	guide_with_vermin("x = 47.6, y = 70")
}

/// The same guide with the vermin 150 yd east of the way: a detour of about 33 s, so the Route now strip shows while
/// the arrow leads there. Set `behavior.whileHereAimSeconds` to 60 (see [`TAKE_DETOURS`]) for the arrow to take it.
pub fn off_the_way_guide() -> String {
	guide_with_vermin("x = 52.6, y = 70")
}

/// The wolves 800 yd south of the player, then the vermin step 500 yd south with two goals of one quest: the vermin
/// at the road and more of them 90 yd east. The step reorder shows the vermin first. Turn it on with [`REORDER_ON`].
pub fn reorder_guide() -> String {
	r#"
HopHopQuest.RegisterGuide({
	id = "test/way", pack = "test", title = "Way", minLevel = 1, maxLevel = 10,
	steps = {
		{ title = "Wolves", goals = { { t = "kill", target = "Young Wolf", npc = 299, count = 8, quest = 33, oi = 1, map = 1429, x = 47.6, y = 85 } } },
		{ title = "Vermin", goals = {
			{ t = "kill", target = "Kobold Vermin", npc = 6, count = 10, quest = 7, oi = 1, map = 1429, x = 47.6, y = 70 },
			{ t = "kill", target = "Kobold Digger", npc = 8, count = 10, quest = 7, oi = 2, map = 1429, x = 50.6, y = 70 },
		} },
	},
})
QUEST = { ["1:1"] = 33, ["2:1"] = 7 }
"#
	.into()
}

/// The reorder's evening with a line on the way: the wolves 800 yd south, the vermin 500 yd south (the reorder shows them
/// first), a level wait that ends the reorder's window, three stops at the wolves, then the candle thieves of quest 60
/// 140 yd south and 30 yd east of the player: a line of a later step that the arrow takes on the way to the vermin, as the
/// hand-ins in Thunder Bluff were in the routing report of 2026-12-02. Turn both planners on with [`REORDER_AND_LINES`].
pub fn reorder_line_guide() -> String {
	let stay = r#"{ title = "Stay", goals = { { t = "goto", map = 1429, x = 47.6, y = 85, r = 10 } } },"#.repeat(3);
	format!(
		r#"
HopHopQuest.RegisterGuide({{
	id = "test/way", pack = "test", title = "Way", minLevel = 1, maxLevel = 10,
	steps = {{
		{{ title = "Wolves", goals = {{ {{ t = "kill", target = "Young Wolf", npc = 299, count = 8, quest = 33, oi = 1, map = 1429, x = 47.6, y = 85 }} }} }},
		{{ title = "Vermin", goals = {{ {{ t = "kill", target = "Kobold Vermin", npc = 6, count = 10, quest = 7, oi = 1, map = 1429, x = 47.6, y = 70 }} }} }},
		{{ title = "Wait", goals = {{ {{ t = "level", level = 6 }} }} }},
		{stay}
		{{ title = "Candles", goals = {{ {{ t = "kill", target = "Kobold Candler", npc = 9, count = 5, quest = 60, oi = 1, map = 1429, x = 48.6, y = 52 }} }} }},
	}},
}})
QUEST = {{ ["1:1"] = 33, ["2:1"] = 7, ["7:1"] = 60 }}
"#
	)
}

/// Setup Lua for [`reorder_line_guide`]: the candles quest in the log, the step reorder and the arrow that takes
/// objectives both on.
pub const REORDER_AND_LINES: &str = r#"stub.world.onQuest(60, { { required = 5, fulfilled = 1 } }, "Candles"); stub.fire("QUEST_LOG_UPDATE")
HopHopQuest.Set("behavior.stepReorder", true); HopHopQuest.Set("behavior.whileHereAim", true); stub.advance(0.6)"#;

/// Setup Lua: the step reorder (behavior.stepReorder) on, the arrow that takes objectives off, so the reorder alone leads.
pub const REORDER_ON: &str = r#"HopHopQuest.Set("behavior.whileHereAim", false); HopHopQuest.Set("behavior.stepReorder", true); stub.advance(0.6)"#;

/// Setup Lua: the arrow takes objectives up to 60 s out of the way.
pub const TAKE_DETOURS: &str = r#"HopHopQuest.Set("behavior.whileHereAimSeconds", 60); stub.advance(0.6)"#;

/// The vermin off the way as a camp: a spot 40 yd across at (52.6, 70), 150 yd east of the way. A player can work its
/// far side, 90 yd west of the centre, and still be on the objective.
pub fn camp_guide() -> String {
	guide_with_vermin("x = 52.6, y = 70, spots = { { x = 52.6, y = 70, r = 40 } }")
}

/// The camp guide with a wide camp (120 yd), as the Thousand Needles report's Unrefined Ore Sample (189 yd): a player at
/// work can stand far from its centre and still be in it.
pub fn wide_camp_guide() -> String {
	guide_with_vermin("x = 52.6, y = 70, spots = { { x = 52.6, y = 70, r = 120 } }")
}

/// Setup Lua: Autopilot's whole mode, with its levers (the live order, the step reorder, the arrow's objectives). The
/// vermin come as a step of the mode's own order, so the arrow holds no line for them.
pub const AUTOPILOT_ON: &str = r#"HopHopQuest.Set("behavior.fastestXp", true); stub.advance(0.6)"#;

/// Setup Lua: Autopilot's hands off alone (Core/Hands.lua), with none of the mode's levers, so the arrow still leads
/// the vermin as a line it took, as in the tests of ui-on-the-way.rs.
pub const HANDS_OFF: &str = r#"HopHopQuest.FastestXP.On = function() return true end; HopHopQuest.Fire("SETTING_CHANGED", "behavior.fastestXp"); stub.advance(0.6)"#;

/// Setup Lua: a Hardcore character (`C_GameRules.IsHardcoreActive`, what the addon reads).
pub const HARDCORE: &str = r#"C_GameRules = C_GameRules or {}; C_GameRules.IsHardcoreActive = function() return true end; stub.advance(0.6)"#;

/// A guide with a deathskip: a stop 150 yd south of the player, then a `die` step, then a stop. With behavior.deathskips
/// on a player of level 10 or less is led to the `die` step; a Hardcore character is never led there.
pub fn deathskip_guide() -> String {
	r#"
HopHopQuest.RegisterGuide({
	id = "test/way", pack = "test", title = "Way", minLevel = 1, maxLevel = 10,
	steps = {
		{ title = "Road", goals = { { t = "goto", map = 1429, x = 47.6, y = 52, r = 10 } } },
		{ title = "Deathskip", goals = { { t = "die", location = "Goldshire", map = 1429, x = 47.6, y = 60 } } },
		{ title = "Town", goals = { { t = "goto", map = 1429, x = 47.6, y = 70, r = 10 } } },
	},
})
QUEST = {}
"#
	.into()
}

fn guide_with_vermin(place: &str) -> String {
	format!(
		r#"
HopHopQuest.RegisterGuide({{
	id = "test/way", pack = "test", title = "Way", minLevel = 1, maxLevel = 10,
	steps = {{
		{{ title = "Wolves", goals = {{ {{ t = "kill", target = "Young Wolf", npc = 299, count = 8, quest = 33, oi = 1, map = 1429, x = 47.6, y = 85 }} }} }},
		{{ title = "Stay", goals = {{ {{ t = "goto", map = 1429, x = 47.6, y = 85, r = 10 }} }} }},
		{{ title = "Stay", goals = {{ {{ t = "goto", map = 1429, x = 47.6, y = 85, r = 10 }} }} }},
		{{ title = "Stay", goals = {{ {{ t = "goto", map = 1429, x = 47.6, y = 85, r = 10 }} }} }},
		{{ title = "Vermin", goals = {{ {{ t = "kill", target = "Kobold Vermin", npc = 6, count = 10, quest = 7, oi = 1, map = 1429, {place} }} }} }},
	}},
}})
QUEST = {{ ["1:1"] = 33, ["5:1"] = 7 }}
"#
	)
}

/// What a play found: the rules that broke, one line each (empty: nothing broke), and what the play covered
/// (`held` and `strip`: frames with a line held and the Route now strip shown, `places`: the arrow's places in order,
/// `closed`: the quests whose work ended).
pub struct Played {
	pub broke: Vec<String>,
	pub stats: serde_json::Value,
}

/// A world and the guides to play in. [`Scene::way`] is Elwynn with a guide of your own; [`Scene::cards`] is the world
/// of the Next stop card tests (Hale's Reach and Merrow Fields on the synthetic codex of free-mode.json).
pub struct Scene {
	before: String,
	/// Lua run after the login: the guides, `QUEST` and `SCN.config`.
	body: String,
	/// Lua run once the kit is loaded: fuzz kinds of the scene.
	after: &'static str,
	saved: String,
	login: bool,
}

thread_local! {
	static CARDS_PACK: crate::codex::CodexPack = crate::codex::write_codex_pack(&crate::codex::fixture("free-mode.json"), &crate::codex::CodexOpts::default());
}

impl Scene {
	/// Elwynn with `guide` (its id must be `test/way`) open and the arrow taking objectives.
	pub fn way(guide: &str) -> Scene {
		Scene {
			before: WORLD.into(),
			body: [TEST_PACK, TEST_SOURCE, guide, "stub.login()", r#"stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)"#, r#"HopHopQuest.Set("behavior.whileHereAim", true); stub.advance(0.6)"#]
				.join("\n"),
			after: "",
			saved: r#"HopHopQuestCharDB = { schema = 1, guide = "test/way" }"#.into(),
			login: false,
		}
	}

	/// A level 20 Human Warrior in Hale's Reach (map 9001, 2,000 yd across: a map percent is 20 yd) with Merrow Fields
	/// (map 9002) a trip away, where the Next stop card has a place to name. The guides of `ui-next-stop-card.rs` are
	/// registered: `test/far` (its arrow in Far Isle), `test/zone`, `test/near`, `test/fields` (the zone guide of
	/// Merrow Fields, its arrow 90,90 there), `test/low` and `test/merrow`. Open one with `E.SetGuide(...)` in `setup`.
	pub fn cards() -> Scene {
		Scene {
			before: codex_world("w.moveTo(9001, 10, 90)\nw.complete({ 7001, 7002, 7003, 7004, 7005, 7106, 7110 })"),
			body: [TEST_PACK, CARD_GUIDES, "stub.advance(0.5)", r#"HopHopQuest.Set("fork.betterWay", false)"#, "QUEST = {}", "SCN_CONFIG = { map = 9001, sx = 20, sy = 20 }"].join("\n"),
			after: "",
			saved: String::new(),
			login: true,
		}
	}

	/// The same character at the middle of Hale's Reach with no quest done, for Free mode (the character's own quest
	/// log as a guide, HopHopQuest_FreeMode). `take(7001, 7002, ...)` puts quests of the codex in the log and `F` is
	/// `HopHopQuest.Free`; start it with `F.Start()` in `setup`. The player does the work of the quest the arrow names
	/// (`byQuest`) and turns it in at its giver. Events of its own are fuzz kinds `pin`, `leaveout` and `take`.
	pub fn free() -> Scene {
		Scene {
			before: codex_world("w.moveTo(9001, 50, 50)"),
			body: [TEST_PACK, "stub.advance(0.5)", FREE_HELPERS, "QUEST = {}", "SCN_CONFIG = { map = 9001, sx = 20, sy = 20 }"].join("\n"),
			after: FREE_FUZZ,
			saved: String::new(),
			login: true,
		}
	}

	/// The same character at (10, 90) in Hale's Reach with Lurkers in the Marsh (7003) in the log and the guide `test/near`
	/// next door, for the Route advice card (UI/RouteAdviceCard.lua; as ui-route-advice-card.rs). The detours of the quests
	/// are stood in (`DETOUR`), a pickup is missed (`MISSED`) and the game's abandon dialog is a stub that waits for the
	/// player (`ASKED`). Open the card with `HopHopQuest.Set("behavior.routeAdvice", true)` and `E.SetGuide("test/near")` in
	/// `setup`. Fuzz kinds of its own: `levelup`, `zone`, `later`, `reload`, `take`, `detour`, `progress`, `finish`, `answer`.
	pub fn advice() -> Scene {
		let before = codex_world(
			"w.moveTo(9001, 10, 90)\nw.titles[7003], w.titles[7001], w.titles[7005], w.titles[701] = \"Lurkers in the Marsh\", \"Gnoll Trouble\", \"Gnoll Ears\", \"Guile of the Raptor\"\nw.onQuest(7003, { 6 })",
		);
		Scene {
			before,
			body: [TEST_PACK, CARD_GUIDES, "stub.advance(0.5)", r#"HopHopQuest.Set("fork.betterWay", false)"#, ADVICE_HELPERS, "QUEST = {}", "SCN_CONFIG = { map = 9001, sx = 20, sy = 20 }"]
				.join("\n"),
			after: ADVICE_FUZZ,
			saved: String::new(),
			login: true,
		}
	}
}

/// The world of the card tests: the maps of the synthetic codex, a level 20 Human Warrior, and `extra` Lua (where it
/// stands, what is done).
fn codex_world(extra: &str) -> String {
	let codex = crate::codex::fixture("free-mode.json");
	let mut frames: Vec<(&String, &serde_json::Value)> = codex["frames"].as_object().unwrap().iter().collect();
	frames.sort_by_key(|(id, _)| id.parse::<u64>().unwrap_or(u64::MAX));
	let maps = frames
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
		.join("\n");
	let pack = CARDS_PACK.with(|p| p.stub_lua.clone());
	format!("{pack}\nlocal w = stub.world\n{maps}\nw.level, w.race, w.raceName, w.faction = 20, \"Human\", \"Human\", \"Alliance\"\nw.class, w.className = \"WARRIOR\", \"Warrior\"\n{extra}")
}

/// Free mode's helpers (as free-mode.rs): the quests of the codex as the log takes them, and `take`.
const FREE_HELPERS: &str = r#"
E, F = HopHopQuest.Engine, HopHopQuest.Free
local Q = {
	[7001] = { { text = "Ridge Gnoll slain: 0/5", required = 5 } },
	[7002] = { { text = "Boar Tusk: 0/4", required = 4, type = "item" } },
	[7003] = { { text = "Marsh Lurker slain: 0/6", required = 6 } },
	[7005] = { { text = "Gnoll Ear: 0/6", required = 6, type = "item" } },
	[7006] = { { text = "Field Rat slain: 0/5", required = 5 } },
	[7007] = { { text = "Ridge Gnoll slain: 0/3", required = 3 } },
}
local TITLE = { [7001] = "Gnoll Trouble", [7002] = "Boar Hunt", [7003] = "Lurkers in the Marsh", [7005] = "Gnoll Ears",
	[7006] = "Rat Problem", [7007] = "Gnoll Bounty" }
FREE_QUESTS = { 7001, 7002, 7003, 7005, 7006, 7007 }
function take(...)
	for _, q in ipairs({ ... }) do if not stub.world.log[q] and not stub.world.completed[q] then stub.world.accept(q, Q[q], TITLE[q]) end end
	stub.advance(1)
end
"#;

/// The fuzz kinds of the Free scene, registered once the kit is loaded: the player pins a quest, leaves one out or
/// takes another from the board, or switches the order (nearest, most XP, balanced).
const FREE_FUZZ: &str = r#"
local function quest(r) return FREE_QUESTS[r(1, #FREE_QUESTS)] end
function SCN.FUZZ.pin(r, at)
	local q = quest(r)
	return { { at = at, kind = "call", name = "pin " .. q, acts = true, fn = function() if stub.world.log[q] then F.Pin(q, true) end end } }
end
function SCN.FUZZ.unpin(r, at)
	return { { at = at, kind = "call", name = "unpin", acts = true, fn = function() local q = F.Pinned(); if q then F.Pin(q, false) end end } }
end
function SCN.FUZZ.leaveout(r, at)
	local q = quest(r)
	return { { at = at, kind = "call", name = "leave out " .. q, acts = true, fn = function() if stub.world.log[q] then F.LeaveOut(q, true) end end } }
end
function SCN.FUZZ.take(r, at)
	local q = quest(r)
	return { { at = at, kind = "call", name = "take " .. q, acts = true, fn = function() take(q) end } }
end
function SCN.FUZZ.pick(r, at)
	local rule = ({ "near", "xp", "balanced" })[r(1, 3)]
	return { { at = at, kind = "set", key = "free.pick", value = rule } }
end
"#;

/// The Route advice scene's world: four quests the log can hold, each with the detour it adds to the guide's next stops,
/// a missed pickup, and the game's abandon dialog standing by.
const ADVICE_HELPERS: &str = r#"
E, RAC, CT = HopHopQuest.Engine, HopHopQuest.UI.RouteAdviceCard, HopHopQuest.UI.ClassToast
ADVICE_QUESTS = { 7003, 7001, 7005, 701 }
ADVICE_OBJ = { [7003] = { 6 }, [7001] = { 5 }, [7005] = { 6 }, [701] = { 12 } }
-- Seconds each quest adds to the next stops: 7003 and 7001 are far, 7005 is on the way, 701 is on the hand-written list.
DETOUR = { [7003] = 420, [7001] = 300, [7005] = 30, [701] = 60 }
MISSED = { { quest = 800, title = "Lost Pickup" } }
local function drop(q) for i, m in ipairs(MISSED) do if m.quest == q then table.remove(MISSED, i) break end end return true end
E.QuestDetour = function(q) return DETOUR[q] end
E.SkippedEarlier = function() return MISSED end
E.PickupDetour = function() return 30 end
E.TakeEarlier, E.DismissEarlier = drop, drop
-- The game's confirmation: the card asks, the player answers in the dialog.
ASKED = nil
HopHopQuest.Compat.AskAbandonQuest = function(q) ASKED = q; return true end
"#;

/// The fuzz kinds of the Route advice scene, registered once the kit is loaded: the player levels up, changes zone,
/// waits ten minutes, reloads the UI, takes a quest, finds a detour changed, makes progress, finishes a quest, or
/// answers the card (acts, keeps or leaves it, or closes it).
const ADVICE_FUZZ: &str = r#"
local function quest(r) return ADVICE_QUESTS[r(1, #ADVICE_QUESTS)] end
local function at(secs, fn, name) return { { at = secs, kind = "call", name = name, fn = fn } } end
function SCN.FUZZ.levelup(r, secs) return at(secs, function() if stub.world.level < 60 then stub.world.setLevel(stub.world.level + 1) end end, "level up") end
function SCN.FUZZ.zone(r, secs) return at(secs, function() stub.fire("ZONE_CHANGED_NEW_AREA") end, "zone") end
function SCN.FUZZ.later(r, secs) return at(secs, function() stub.now = stub.now + 700 end, "700 s later") end
function SCN.FUZZ.reload(r, secs) return at(secs, function() RAC.Reload() end, "reload") end
function SCN.FUZZ.take(r, secs)
	local q = quest(r)
	return at(secs, function(S)
		if stub.world.log[q] or stub.world.completed[q] then return end
		stub.world.accept(q, ADVICE_OBJ[q])
		S.taken = S.taken or {}
		S.taken[q] = GetTime()
	end, "take " .. q)
end
function SCN.FUZZ.detour(r, secs)
	local q, v = quest(r), r(10, 600)
	return at(secs, function() DETOUR[q] = v end, "detour " .. q .. " " .. v)
end
function SCN.FUZZ.progress(r, secs)
	local q = quest(r)
	local n = r(1, ADVICE_OBJ[q][1])
	return at(secs, function() if stub.world.log[q] then stub.world.progress(q, 1, n) end end, "progress " .. q .. " " .. n)
end
function SCN.FUZZ.finish(r, secs)
	local q = quest(r)
	return at(secs, function() if stub.world.log[q] then stub.world.finish(q) end end, "finish " .. q)
end
function SCN.FUZZ.answer(r, secs)
	local pick = r(1, 4)
	return at(secs, function(S)
		local m = CT.current
		if not (m and m.kind == "routeadvice") then return end
		local q, act, off = m.where.quest, m.act and m.act.label, m.off and m.off.label
		if pick == 1 and m.act then
			m.act.run()
			-- Abandon only asks: the quest leaves the log when the player confirms in the game's dialog.
			if act == "Abandon" and ASKED == q then
				stub.world.abandon(q)
				S.closed[q] = S.now
			end
		elseif pick == 2 and m.off then
			m.off.run()
			if off == "Keep it" then S.kept = S.kept or {}; S.kept[q] = true end
		else
			CT.Hide() -- closing is no answer
		end
	end, "answer " .. pick)
end
"#;

/// The guides of the card scene.
const CARD_GUIDES: &str = r#"
HopHopQuest.Set("behavior.suggestFrom", "test")
local function guide(id, o, map, x, y)
	HopHopQuest.RegisterGuide({ id = id, pack = "test", title = o.title, zone = o.zone, minLevel = o.lo or 1, maxLevel = o.hi or 60, steps = {
		{ title = "Stop", goals = { { t = "goto", map = map, x = x, y = y, text = "Stop" } } } } })
end
guide("test/far", { title = "Far" }, 9003, 50, 50)
guide("test/zone", { title = "Zone" }, 9001, 95, 10)
guide("test/near", { title = "Near" }, 9001, 12, 88)
guide("test/low", { title = "Low", lo = 5, hi = 15 }, 9001, 95, 10)
guide("test/merrow", { title = "Merrow", zone = 9002, lo = 18, hi = 25 }, 9002, 50, 50)
guide("test/fields", { title = "Fields", zone = 9002, lo = 18, hi = 25 }, 9002, 90, 90)
"#;

/// The seeds a random-evening test plays: `1..=default`, or the range named by SCENARIO_SEEDS (`1-500` or `40`, which
/// means `1-40`). The default keeps CI quick; the variable is how a thread hunts for faults on more seeds.
pub fn seeds(default: u32) -> std::ops::RangeInclusive<u32> {
	let Ok(v) = std::env::var("SCENARIO_SEEDS") else { return 1..=default };
	let n = |s: &str| s.trim().parse::<u32>().ok();
	match v.split_once('-') {
		Some((a, b)) => match (n(a), n(b)) {
			(Some(a), Some(b)) if a <= b => a..=b,
			_ => 1..=default,
		},
		None => n(&v).map_or(1..=default, |b| 1..=b),
	}
}

/// `n` times SCENARIO_SCALE (default 1): the way to play longer evenings with more events than CI does.
pub fn scale(n: u32) -> u32 {
	n * std::env::var("SCENARIO_SCALE").ok().and_then(|v| v.trim().parse::<u32>().ok()).filter(|k| *k >= 1).unwrap_or(1)
}

/// Collects what the seeds of a random-evening test found. A failure stops the test at once, unless SCENARIO_KEEP_GOING
/// is set: then every seed plays, and `finish` lists each failing seed with its first fault line.
#[derive(Default)]
pub struct Hunt(Vec<(String, String)>);

impl Hunt {
	pub fn seed(&mut self, label: &str, broke: &[String]) {
		if broke.is_empty() {
			return;
		}
		let full = format!("{label}:\n{}", broke.join("\n"));
		if std::env::var_os("SCENARIO_KEEP_GOING").is_none() {
			panic!("{full}");
		}
		self.0.push((format!("{label}: {}", broke[0].lines().next().unwrap_or("")), full));
	}

	pub fn finish(self) {
		if self.0.is_empty() {
			return;
		}
		let head: Vec<&str> = self.0.iter().map(|(h, _)| h.as_str()).collect();
		eprintln!("HUNT-FAILURES {}\n{}", self.0.len(), head.join("\n"));
		panic!("{} seeds broke a rule:\n{}", self.0.len(), head.join("\n"));
	}
}

/// Plays a scenario in the Elwynn scene and returns what the rules found, one line each (empty: nothing broke).
/// `setup` is Lua run before the play (settings), `events` a Lua list of events (see tests/lua/scenario.lua),
/// `seconds` the length. The failure line is followed by the frames around it.
pub fn play(guide: &str, setup: &str, events: &str, seconds: u32) -> Vec<String> {
	played(guide, setup, &format!("events = {events}"), seconds).broke
}

/// [`play`] with the rest of the options of `SCN.play` given as Lua (`events = ..., seed = 3`), and the coverage.
pub fn played(guide: &str, setup: &str, options: &str, seconds: u32) -> Played {
	played_in(&Scene::way(guide), setup, options, seconds)
}

/// Closes Install and marks it seen for the character, so no later login opens it again.
const CLOSE_INSTALL: &str = "if HopHopQuest.UI and HopHopQuest.UI.Welcome then HopHopQuest.UI.Welcome.Hide() end\nHopHopQuest.CharState().welcomeSeen = 1";

/// [`played`] in any scene.
pub fn played_in(scene: &Scene, setup: &str, options: &str, seconds: u32) -> Played {
	// SCENARIO_BEFORE and SCENARIO_AFTER: seconds of frames to print around a fault (default 6 and 2).
	let secs = |name: &str, default: u32| std::env::var(name).ok().and_then(|v| v.trim().parse::<u32>().ok()).unwrap_or(default);
	let (before, after) = (secs("SCENARIO_BEFORE", 6), secs("SCENARIO_AFTER", 2));
	let script = [
		scene.body.as_str(),
		// A new account opens Install at login, and cards wait while it is up: close it as the player does.
		CLOSE_INSTALL,
		setup,
		SCENARIO.as_str(),
		"if SCN_CONFIG then SCN.config(SCN_CONFIG) end",
		scene.after,
		&format!("local r = SCN.play({{ quest = QUEST, seconds = {seconds}, {options} }}); emit(SCN.report(r, {before}, {after})); emit(r.stats)"),
	]
	.join("\n");
	let out = emitted(&RunAddon {
		// The party stub: solo until a `party` event joins a member (tests/lua/scenario.lua EVENTS.party).
		stubs: vec!["stub_world.lua", "stub_party.lua"],
		before: scene.before.clone(),
		addons: vec![Addon::name("HopHopQuest")],
		saved: if scene.saved.is_empty() { vec![] } else { vec![("HopHopQuest".into(), scene.saved.clone())] },
		login: scene.login,
		script,
	});
	let broke = out[0].as_array().map(|a| a.as_slice()).unwrap_or(&[]).iter().map(|v| v.as_str().unwrap().to_string()).collect();
	Played { broke, stats: out[1].clone() }
}

/// Runs the rules over frames made by hand, in Lua (`{ fr(0, { ... }), fr(1, { ... }) }`, with `fr(t, fields)` filling
/// in a place at 50, 50): the tests of the rules themselves. `state` is a Lua table of what the scenario knew
/// (`{ closed = { [7] = 3 }, skipped = {} }`). Returns what each rule found, `rule: message`.
pub fn check(frames: &str, state: &str) -> Vec<String> {
	check_rules(frames, state, "nil")
}

/// [`check`] with the rules named (a Lua list, `{ "no-flip-flop" }`): the way to run a pending rule.
pub fn check_rules(frames: &str, state: &str, rules: &str) -> Vec<String> {
	let script = [
		SCENARIO.as_str(),
		"local function fr(t, o) o.t = t; o.x = o.x or 50; o.y = o.y or 50; return o end",
		&format!("local out = {{}}; for _, v in ipairs(SCN.check({frames}, {state}, {rules})) do out[#out + 1] = v.rule .. \": \" .. v.msg end; emit(out)"),
	]
	.join("\n");
	let out = emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: WORLD.into(),
		addons: vec![Addon::files("HopHopQuest", &["Core/Core.xml"])],
		saved: vec![("HopHopQuest".into(), r#"HopHopQuestCharDB = { schema = 1 }"#.into())],
		script,
		..Default::default()
	});
	out[0].as_array().map(|a| a.as_slice()).unwrap_or(&[]).iter().map(|v| v.as_str().unwrap().to_string()).collect()
}
