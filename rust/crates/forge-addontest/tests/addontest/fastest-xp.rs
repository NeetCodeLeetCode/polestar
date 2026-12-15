//! behavior.fastestXp "Fastest XP" (addon/HopHopQuest/Core/FastestXP.lua): one switch that writes the fastest value into
//! each real setting, keeps what it replaced, reads "customized" after a hand change, and puts back only what the
//! player did not change since. Real Core manifest, stub world.

use forge_addontest::{emitted, Addon, RunAddon, TEST_PACK, TEST_SOURCE};
use serde_json::{json, Value};

const WORLD: &str = r#"
local w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.moveTo(1429, 48, 42)
w.titles[701] = "Guile of the Raptor"
"#;

// A listed slow quest (701), so the engine's reaction to the written settings shows.
const GUIDE: &str = r#"
HopHopQuest.RegisterGuide({
	id = "test/fast", pack = "test", title = "Fast", minLevel = 30, maxLevel = 40, steps = {
		{ title = "Tor'gan", goals = {
			{ t = "accept", quest = 701, title = "Guile of the Raptor", npc = 2561, npcName = "Tor'gan", map = 1429, x = 48.9, y = 41.6 },
		} },
	},
})
"#;

const HELPERS: &str = r#"
E = HopHopQuest.Engine
FX = HopHopQuest.FastestXP
function flush() stub.advance(0.25) end
function status() return E.GetStepView(1).goals[1].status end
-- Every value the mode writes, as the settings hold them.
function held()
	local out = {}
	for key in pairs(FX.Values()) do out[key] = HopHopQuest.Get(key) end
	return out
end
"#;

fn run(before: &str, script: &str) -> Value {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: format!("{WORLD}{before}"),
		addons: vec![Addon::files("HopHopQuest", &["Core/Core.xml"])],
		saved: [("HopHopQuest".to_string(), r#"HopHopQuestCharDB = { schema = 1, guide = "test/fast" }"#.to_string())].into_iter().collect(),
		script: [TEST_PACK, TEST_SOURCE, GUIDE, HELPERS, "stub.login()", r#"stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)"#, "flush()", script].join("\n"),
		..Default::default()
	})
	.remove(0)
}

#[test]
fn it_is_off_by_default_and_changes_nothing_until_turned_on() {
	let out = run("", r#"emit({ on = FX.On(), state = FX.State(), reorder = HopHopQuest.Get("behavior.stepReorder"), slow = HopHopQuest.Get("behavior.skipSlow") })"#);
	assert_eq!(out, json!({ "on": false, "state": "off", "reorder": false, "slow": false }));
}

#[test]
fn turning_it_on_writes_the_value_of_every_lever() {
	let out = run(
		"",
		r#"
		HopHopQuest.Set("behavior.fastestXp", true)
		local want, bad = FX.Values(), {}
		for key, value in pairs(want) do if HopHopQuest.Get(key) ~= value then bad[#bad + 1] = key end end
		emit({ state = FX.State(), bad = #bad, n = (function() local n = 0 for _ in pairs(want) do n = n + 1 end return n end)(),
			aim = HopHopQuest.Get("behavior.whileHereAim"), reorder = HopHopQuest.Get("behavior.stepReorder"),
			slow = HopHopQuest.Get("behavior.skipSlow"), rare = HopHopQuest.Get("behavior.rareDrops"), death = HopHopQuest.Get("behavior.deathskips") })"#,
	);
	assert_eq!(out["bad"], 0, "each setting holds the mode's value: {out}");
	assert_eq!(out["state"], "on");
	assert!(out["n"].as_u64().unwrap() >= 17, "the levers of the Core manifest are all in force: {out}");
	assert_eq!(out["aim"], true);
	assert_eq!(out["reorder"], true);
	assert_eq!(out["slow"], true);
	assert_eq!(out["rare"], "hide");
	assert_eq!(out["death"], false, "no dying on purpose in the fastest route");
}

// Route choices with no opinion in them: with Autopilot on, the recommended next zone opens and the next guide loads at
// a guide's end, with no window that asks. Off puts the asking back.
#[test]
fn autopilot_answers_the_next_zone_and_the_guide_end_and_off_asks_again() {
	let out = run(
		"",
		r#"
		local before = { zone = HopHopQuest.Get("behavior.routeChoice"), done = HopHopQuest.Get("behavior.guideEnd") }
		HopHopQuest.Set("behavior.fastestXp", true)
		local on = { zone = HopHopQuest.Get("behavior.routeChoice"), done = HopHopQuest.Get("behavior.guideEnd") }
		HopHopQuest.Set("behavior.fastestXp", false)
		emit({ before = before, on = on, off = { zone = HopHopQuest.Get("behavior.routeChoice"), done = HopHopQuest.Get("behavior.guideEnd") } })"#,
	);
	assert_eq!(out, json!({ "before": { "zone": "ask", "done": "ask" }, "on": { "zone": "recommended", "done": "continue" }, "off": { "zone": "ask", "done": "ask" } }));
}

#[test]
fn a_setting_the_player_changed_by_hand_reads_customized_and_the_mode_stays_on() {
	let out = run(
		"",
		r#"
		HopHopQuest.Set("behavior.fastestXp", true)
		HopHopQuest.Set("behavior.whileHereTurninSeconds", 40)
		local changed = {}
		for _, lv in ipairs(FX.Changed()) do changed[#changed + 1] = lv.key end
		emit({ on = FX.On(), state = FX.State(), changed = changed })"#,
	);
	assert_eq!(out, json!({ "on": true, "state": "customized", "changed": ["behavior.whileHereTurninSeconds"] }));
}

#[test]
fn turning_it_off_puts_back_what_it_replaced_and_keeps_a_hand_change() {
	let out = run(
		"",
		r#"
		HopHopQuest.Set("behavior.whileHereRadius", 250)
		HopHopQuest.Set("behavior.skipGrey", false)
		HopHopQuest.Set("behavior.fastestXp", true)
		local during = { radius = HopHopQuest.Get("behavior.whileHereRadius"), grey = HopHopQuest.Get("behavior.skipGrey") }
		HopHopQuest.Set("behavior.stepReorder", false) -- the player turns one off by hand
		HopHopQuest.Set("behavior.fastestXp", false)
		emit({ during = during, radius = HopHopQuest.Get("behavior.whileHereRadius"), grey = HopHopQuest.Get("behavior.skipGrey"),
			reorder = HopHopQuest.Get("behavior.stepReorder"), aim = HopHopQuest.Get("behavior.whileHereAim"), slow = HopHopQuest.Get("behavior.skipSlow"),
			rare = HopHopQuest.Get("behavior.rareDrops"), state = FX.State(), undo = HopHopQuest.GetStored("fastest.undo") })"#,
	);
	assert_eq!(out["during"], json!({ "radius": 180, "grey": true }), "on: the mode's values");
	assert_eq!(out["radius"], 250, "the value the player had comes back");
	assert_eq!(out["grey"], false, "so does a setting they had turned off");
	assert_eq!(out["reorder"], false, "the setting they changed by hand is theirs");
	assert_eq!(out["aim"], false);
	assert_eq!(out["slow"], false);
	assert_eq!(out["rare"], "optional");
	assert_eq!(out["state"], "off");
	assert_eq!(out["undo"], Value::Null, "nothing is kept once it is off");
}

#[test]
fn restore_writes_the_values_again_and_the_old_ones_still_come_back_at_the_end() {
	let out = run(
		"",
		r#"
		HopHopQuest.Set("behavior.whileHereRadius", 250)
		HopHopQuest.Set("behavior.fastestXp", true)
		HopHopQuest.Set("behavior.whileHereRadius", 100)
		local custom = FX.State()
		local done = FX.Reapply()
		local after = { state = FX.State(), radius = HopHopQuest.Get("behavior.whileHereRadius"), n = #done }
		HopHopQuest.Set("behavior.fastestXp", false)
		emit({ custom = custom, after = after, radius = HopHopQuest.Get("behavior.whileHereRadius") })"#,
	);
	assert_eq!(out["custom"], "customized");
	assert_eq!(out["after"], json!({ "state": "on", "radius": 180, "n": 1 }));
	assert_eq!(out["radius"], 250, "what the player had before the mode, not the value it wrote");
}

#[test]
fn a_hardcore_character_keeps_the_arrow_and_deathskips_as_they_are() {
	let out = run(
		"C_GameRules = { IsHardcoreActive = function() return true end }",
		r#"
		HopHopQuest.Set("behavior.fastestXp", true)
		local values = FX.Values()
		emit({ aim = HopHopQuest.Get("behavior.whileHereAim"), seconds = HopHopQuest.Get("behavior.whileHereAimSeconds"), death = HopHopQuest.Get("behavior.deathskips"),
			reorder = HopHopQuest.Get("behavior.stepReorder"), slow = HopHopQuest.Get("behavior.skipSlow"),
			left = values["behavior.whileHereAim"] == nil and values["behavior.deathskips"] == nil, state = FX.State() })"#,
	);
	assert_eq!(out["aim"], false, "no arrow that leaves the guide by itself");
	assert_eq!(out["death"], false);
	assert_eq!(out["seconds"], 15);
	assert_eq!(out["reorder"], true, "the other levers apply");
	assert_eq!(out["slow"], true);
	assert_eq!(out["left"], true, "neither is among the values it writes");
	assert_eq!(out["state"], "on", "left alone is not a hand change");
}

#[test]
fn a_profile_switch_or_a_batch_does_not_apply_or_release_it() {
	let out = run(
		"",
		r#"
		HopHopQuest.Fire("SETTING_CHANGED", "", nil)
		local first = HopHopQuest.Get("behavior.stepReorder")
		HopHopQuest.Fire("SETTING_CHANGED", "behavior", nil)
		emit({ first = first, reorder = HopHopQuest.Get("behavior.stepReorder"), on = FX.On() })"#,
	);
	assert_eq!(out, json!({ "first": false, "reorder": false, "on": false }));
}

#[test]
fn the_engine_follows_the_written_settings() {
	let out = run(
		"",
		r#"
		local before = status()
		HopHopQuest.Set("behavior.fastestXp", true); flush()
		local on = status()
		HopHopQuest.Set("behavior.fastestXp", false); flush()
		emit({ before = before, on = on, off = status() })"#,
	);
	assert_ne!(out["before"], "na", "offered: {out}");
	assert_eq!(out["on"], "na", "Skip slow quests, written by the mode, leaves the listed quest out: {out}");
	assert_eq!(out["off"], out["before"], "and turning the mode off brings it back");
}

#[test]
fn the_command_turns_it_on_and_off_and_says_its_state() {
	let out = run(
		"",
		r#"
		HopHopQuest.RunCommand("autopilot on")
		local on = FX.On()
		HopHopQuest.Set("behavior.whileHereRadius", 100)
		HopHopQuest.RunCommand("autopilot restore")
		local radius = HopHopQuest.Get("behavior.whileHereRadius")
		HopHopQuest.RunCommand("autopilot")
		HopHopQuest.RunCommand("autopilot off")
		local off = FX.On()
		HopHopQuest.RunCommand("fast on") -- the name it had before it was Autopilot
		local old = FX.On()
		HopHopQuest.RunCommand("fast off")
		emit({ on = on, radius = radius, off = off, old = old, after = FX.On() })"#,
	);
	assert_eq!(out, json!({ "on": true, "radius": 180, "off": false, "old": true, "after": false }));
}

// Rare-drop quests hidden by the mode are for level-range guides only: a Class guide keeps its optional start.
const DROPS: &str = r#"
HopHopQuest.RegisterGuide({
	id = "test/fast", pack = "test", title = "Drops", CATEGORY minLevel = 1, maxLevel = 30,
	steps = {
		{ title = "Woods", goals = {
			{ t = "kill", target = "Kobold Vermin", npc = 6, count = 10, map = 1429, x = 47.6, y = 35.1 },
			{ t = "collect", item = 2794, itemName = "An Old History Book", count = 1, optional = true, map = 1429, x = 48.5, y = 40.5 },
			{ t = "accept", quest = 337, title = "An Old History Book", item = 2794, itemName = "An Old History Book", optional = true },
		} },
	},
})
"#;

fn drops(category: &str) -> Value {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: WORLD.into(),
		addons: vec![Addon::files("HopHopQuest", &["Core/Core.xml"])],
		saved: [("HopHopQuest".to_string(), r#"HopHopQuestCharDB = { schema = 1, guide = "test/fast" }"#.to_string())].into_iter().collect(),
		script: [
			TEST_PACK,
			TEST_SOURCE,
			&DROPS.replace("CATEGORY", category),
			HELPERS,
			"stub.login()",
			r#"stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)"#,
			r#"HopHopQuest.Set("behavior.fastestXp", true); flush()"#,
			r#"local out = {} for i, g in ipairs(E.GetStepView(1).goals) do out[i] = g.status end
			emit({ out, E.IsLeveling(), HopHopQuest.Get("behavior.rareDrops") })"#,
		]
		.join("\n"),
		..Default::default()
	})
	.remove(0)
}

#[test]
fn the_mode_hides_rare_drop_quests_in_a_leveling_guide_only() {
	let leveling = drops("");
	let class = drops(r#"category = "Class","#);
	assert_eq!(leveling[0][1], "na", "hidden until the item drops: {leveling}");
	assert_eq!(leveling[0][2], "na");
	assert_eq!(leveling[1], true);
	assert_ne!(class[0][1], "na", "a Class guide keeps its optional start: {class}");
	assert_ne!(class[0][2], "na");
	assert_eq!(class[1], false);
	assert_eq!(class[2], "hide", "the setting itself is still written");
}

#[test]
fn all_off_and_defaults_put_back_what_fastest_xp_wrote() {
	// The radius is a setting no My features row names; auto-accept is on by default and the player turned it off.
	let out = run(
		"",
		r#"
		HopHopQuest.Set("behavior.whileHereRadius", 100)
		HopHopQuest.Set("behavior.autoAccept", false)
		HopHopQuest.Set("behavior.fastestXp", true)
		local on = { radius = HopHopQuest.Get("behavior.whileHereRadius"), accept = HopHopQuest.Get("behavior.autoAccept") }
		HopHopQuest.Fork.AllOff()
		local off = { on = FX.On(), radius = HopHopQuest.Get("behavior.whileHereRadius"), accept = HopHopQuest.Get("behavior.autoAccept"),
			undo = HopHopQuest.Get("fastest.undo") ~= nil }
		HopHopQuest.Set("behavior.whileHereRadius", 100)
		HopHopQuest.Set("behavior.fastestXp", true)
		HopHopQuest.Fork.Defaults()
		emit({ on = on, off = off, radiusDefaults = HopHopQuest.Get("behavior.whileHereRadius"), fastDefaults = FX.On(), undoDefaults = HopHopQuest.Get("fastest.undo") ~= nil })"#,
	);
	assert_eq!(out["on"], json!({ "radius": 180, "accept": true }), "the mode writes its values: {out}");
	assert_eq!(out["off"], json!({ "on": false, "radius": 100, "accept": false, "undo": false }), "All off puts back what the player had: {out}");
	assert_eq!(out["fastDefaults"], false, "{out}");
	assert_eq!(out["undoDefaults"], false, "Defaults leaves no saved values behind: {out}");
}

#[test]
fn turning_it_on_or_off_says_one_line_and_the_command_lists_the_settings() {
	let out = run(
		"",
		r#"
		local levers = 0
		for _ in pairs(FX.Values()) do levers = levers + 1 end
		stub.messages = {}
		HopHopQuest.Set("behavior.fastestXp", true)
		local on, first = #stub.messages, stub.messages[1] or ""
		stub.messages = {}
		HopHopQuest.RunCommand("autopilot")
		local listed = #stub.messages
		stub.messages = {}
		HopHopQuest.Set("behavior.fastestXp", false)
		emit({ on = on, says = first:find("It changed", 1, true) ~= nil and first:find("/hophopquest autopilot lists them", 1, true) ~= nil,
			listedAll = listed >= levers + 1, off = #stub.messages })"#,
	);
	assert_eq!(out, json!({ "on": 1, "says": true, "listedAll": true, "off": 1 }));
}

#[test]
fn the_next_stop_row_is_unavailable_while_autopilot_is_off() {
	let out = emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		addons: vec![Addon::name("HopHopQuest")],
		login: true,
		script: r#"stub.advance(1)
assert(HopHopQuest.UI.LoadOptions())
local c = HopHopQuest.UI.Options.HomeControl("behavior.nextStop")
local off = c.disabled()
HopHopQuest.Set("behavior.fastestXp", true)
emit({ off = off, on = c.disabled() })"#
			.into(),
		..Default::default()
	})
	.remove(0);
	assert_eq!(out, json!({ "off": true, "on": false }));
}

// Best settings (My features > Routing and arrow): one click puts the routing mix in force. The mix is FX.LEVERS, the
// one table the sims move.
#[test]
fn best_settings_turns_autopilot_on_and_sets_the_mix() {
	let out = run(
		"",
		r#"
		FX.Best()
		local function on(id) return HopHopQuest.Fork.On(id) end
		emit({ state = FX.State(), reorder = HopHopQuest.Get("behavior.stepReorder"), xp = HopHopQuest.Get("behavior.stepReorderXp"),
			live = on("liveOrder"), list = on("onTheWayList"), shared = on("sharedWork"), toast = on("onTheWayToast"),
			worth = on("worthIt"), land = on("landSpeed"), aim = HopHopQuest.Get("behavior.whileHereAim"),
			slow = HopHopQuest.Get("behavior.skipSlow") })"#,
	);
	assert_eq!(
		out,
		json!({ "state": "on", "reorder": true, "xp": false, "live": false, "list": true, "shared": true, "toast": true, "worth": true,
			"land": true, "aim": true, "slow": true })
	);
}

// The mix Best settings sets is the one the sims of 2026-12-03 and 12-04 proved (docs/FASTEST-XP.md). It is written out
// here, apart from FX.LEVERS, so a change to the table needs a change here too, and with it new sim proof.
// Not in the mix, by design: the answers that are the player's opinion (group quests, dungeons, lost quests, gathering
// spots, the route style) and the marker's look.
#[test]
fn best_settings_is_the_mix_the_sims_proved_and_leaves_opinions_alone() {
	let out = run(
		"",
		r#"
		HopHopQuest.Set("behavior.groupQuests", "skip")
		HopHopQuest.Set("behavior.dungeons", "run")
		HopHopQuest.Set("behavior.lostQuests", "skip")
		HopHopQuest.Set("behavior.whileHereGather", true)
		HopHopQuest.Set("behavior.whileHereDungeons", true)
		HopHopQuest.Set("nav.routeStyle", "roads")
		FX.Best()
		local mix = {}
		for _, lv in ipairs(FX.LEVERS) do mix[lv.key] = lv.value end
		emit({ mix = mix, state = FX.State(), group = HopHopQuest.Get("behavior.groupQuests"), dungeons = HopHopQuest.Get("behavior.dungeons"),
			lost = HopHopQuest.Get("behavior.lostQuests"), gather = HopHopQuest.Get("behavior.whileHereGather"),
			hereDungeons = HopHopQuest.Get("behavior.whileHereDungeons"), style = HopHopQuest.Get("nav.routeStyle") })"#,
	);
	assert_eq!(
		out["mix"],
		json!({
			// the arrow takes nearby work, and everything it needs around it
			"behavior.whileHere": true, "behavior.whileHereRadius": 180, "behavior.whileHereTurnins": true,
			"behavior.whileHereTurninSeconds": 20, "behavior.whileHereFlights": true, "behavior.whileHereVendors": true,
			"behavior.whileHereSellSlots": 4, "behavior.whileHereRepairPercent": 30,
			"behavior.whileHereAim": true, "behavior.whileHereAimSeconds": 15,
			// the step reorder on and the order by XP and the live order off; Route advice off
			"behavior.stepReorder": true, "behavior.stepReorderXp": false, "fork.liveOrder": false, "behavior.routeAdvice": false,
			// skips and automation
			"behavior.skipSlow": true, "behavior.skipGrey": true, "behavior.rareDrops": "hide",
			"behavior.autoAccept": true, "behavior.autoTurnin": true,
			// the route decides: next stop, zone choice, next guide, travel, no deathskips
			"behavior.nextStop": true, "behavior.routeChoice": "recommended", "behavior.guideEnd": "continue",
			"nav.travel": true, "fork.landSpeed": true, "behavior.deathskips": false,
			// the camp that finishes the work soonest, and the nearest work first in it
			"fork.campPick": true, "fork.campNearestFirst": true,
			// the On the way work: one list, shared kills, the toast, the worth-it verdict
			"fork.onTheWayList": true, "fork.sharedWork": true, "fork.onTheWayToast": true, "fork.worthIt": true,
			// the quest skulls
			"qol.questDB": true, "qol.nameplateIcons": true, "fork.plateLoud": true, "fork.plateRange": true,
		}),
		"{out}"
	);
	assert_eq!(out["state"], "on");
	assert_eq!(
		json!([out["group"], out["dungeons"], out["lost"], out["gather"], out["hereDungeons"], out["style"]]),
		json!(["skip", "run", "skip", true, true, "roads"]),
		"Best settings leaves the player's own answers as they are: {out}"
	);
}

#[test]
fn best_settings_overwrites_a_change_by_hand_and_autopilot_off_puts_the_old_values_back() {
	let out = run(
		"",
		r#"
		HopHopQuest.Set("fork.liveOrder", true)
		HopHopQuest.Set("fork.landSpeed", false)
		HopHopQuest.Set("behavior.skipSlow", false)
		FX.Best()
		local first = { slow = HopHopQuest.Get("behavior.skipSlow"), live = HopHopQuest.Fork.On("liveOrder"), land = HopHopQuest.Fork.On("landSpeed") }
		HopHopQuest.Set("behavior.stepReorder", false)
		HopHopQuest.Set("behavior.whileHereAim", false)
		local custom = FX.State()
		FX.Best() -- on and customized: writes the mix again
		local again = { state = FX.State(), reorder = HopHopQuest.Get("behavior.stepReorder"), aim = HopHopQuest.Get("behavior.whileHereAim") }
		HopHopQuest.Set("behavior.fastestXp", false)
		emit({ first = first, custom = custom, again = again, slow = HopHopQuest.Get("behavior.skipSlow"), live = HopHopQuest.Fork.On("liveOrder"),
			land = HopHopQuest.Fork.On("landSpeed"), reorder = HopHopQuest.Get("behavior.stepReorder") })"#,
	);
	assert_eq!(out["first"], json!({ "slow": true, "live": false, "land": true }), "{out}");
	assert_eq!(out["custom"], "customized");
	assert_eq!(out["again"], json!({ "state": "on", "reorder": true, "aim": true }), "{out}");
	assert_eq!(out["slow"], false, "what the player had comes back: {out}");
	assert_eq!(out["live"], true, "{out}");
	assert_eq!(out["land"], false, "{out}");
	assert_eq!(out["reorder"], false, "{out}");
}

#[test]
fn the_best_settings_row_is_first_in_routing_and_hidden_with_its_switch_off() {
	let out = emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		addons: vec![Addon::name("HopHopQuest")],
		login: true,
		script: r#"stub.advance(1)
assert(HopHopQuest.UI.LoadOptions())
local row
for _, c in ipairs(HopHopQuest.UI.Options.AllControls()) do
	if c.kind == "button" and c.label == "Best settings" then row = c end
end
local shown = row ~= nil and row.needs()
HopHopQuest.Set("fork.bestSettings", false)
local hidden = row ~= nil and not row.needs()
HopHopQuest.Set("fork.bestSettings", nil)
row.onClick()
emit({ found = row ~= nil, shown = shown, hidden = hidden, on = HopHopQuest.FastestXP.On(), section = row and row.psSection and row.psSection.name })"#
			.into(),
		..Default::default()
	})
	.remove(0);
	assert_eq!(out["found"], true, "{out}");
	assert_eq!(out["shown"], true);
	assert_eq!(out["hidden"], true);
	assert_eq!(out["on"], true, "the button turns Autopilot on");
}
