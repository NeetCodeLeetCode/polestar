//! The fork's switches (addon/HopHopQuest/Core/ForkFlags.lua, the "My features" page). A feature with a setting of its
//! own is off when that setting is off. A feature that always ran has a setting fork.<id>, on by default: off, the
//! game acts as upstream acts. One test for the registry and the two buttons, then one per hook with its switch off.
//! Real Core manifest, stub world.

use forge_addontest::{emitted, Addon, RunAddon, TEST_PACK, TEST_SOURCE};
use serde_json::{json, Value};

// A level-20 Human in Elwynn; Grey done (101) is handed in.
const WORLD: &str = r#"
local w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.moveTo(1429, 50, 50)
w.race, w.raceName, w.faction, w.class, w.className = "Human", "Human", "Alliance", "WARRIOR", "Warrior"
w.level = 20
"#;

// Grey done (101) is handed in before the login.
const DONE: &str = "stub.world.complete({ 101 })\n";

// 1 accept 101 (done) · 2 a trip · 3 accept 102 (never taken) · 4 hand-ins · 5 and 6 trips on. With 101 handed in,
// placement starts at step 5: it passes the trip and the quest 102, listed as skipped earlier.
const GUIDES: &str = r#"
HopHopQuest.RegisterGuide({ id = "test/low", pack = "test", title = "Low", faction = "Alliance", minLevel = 1, maxLevel = 30, steps = {
	{ goals = { { t = "accept", quest = 101, title = "Grey done", qlvl = 5 } } },
	{ goals = { { t = "goto", map = 1429, x = 10, y = 10, label = "Farm" } } },
	{ goals = { { t = "accept", quest = 102, title = "Grey not done", qlvl = 6 } } },
	{ goals = { { t = "turnin", quest = 102, title = "Grey not done" }, { t = "turnin", quest = 101, title = "Grey done" } } },
	{ goals = { { t = "goto", map = 1429, x = 20, y = 20, label = "Town" } } },
	{ goals = { { t = "goto", map = 1429, x = 30, y = 30, label = "Camp" } } },
} })
"#;

const SETUP: &str = r#"
E = HopHopQuest.Engine
Fork = HopHopQuest.Fork
function flush() stub.advance(0.25) end
function snapshot()
	local listed = #E.SkippedEarlier()
	return { at = E.GetStepIndex(), line = E.PlacementLine() or false, listed = listed }
end
stub.login()
stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)
"#;

// `fork` is the body of the saved fork table: the switches this test puts off.
fn run(fork: &str, script: &str) -> Value {
	run_in(DONE, fork, script)
}

fn run_in(extra: &str, fork: &str, script: &str) -> Value {
	let saved = format!("HopHopQuestDB = {{ schema = 1, settings = {{ behavior = {{ skipGrey = false, autoSelectGuide = false }}, fork = {{ {fork} }} }} }}; HopHopQuestCharDB = nil");
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: format!("{WORLD}{extra}"),
		addons: vec![Addon::files("HopHopQuest", &["Core/Core.xml"])],
		saved: vec![("HopHopQuest".into(), saved)],
		script: format!("{TEST_PACK}\n{TEST_SOURCE}\n{GUIDES}\n{SETUP}{script}"),
		..Default::default()
	})
	.remove(0)
}

#[test]
fn every_switch_is_on_by_default_and_an_unknown_one_reads_on() {
	let out = run(
		"",
		r#"
		local off, startsOff = {}, {}
		for _, s in ipairs(Fork.List()) do
			if not Fork.On(s.id) then off[#off + 1] = s.id end
			if Fork.StartsOff(s.id) then startsOff[#startsOff + 1] = s.id end
		end
		table.sort(off)
		table.sort(startsOff)
		-- The test loads Core only: the Nav, QoL and UI modules' own defaults (liminalScroll, nextStop) are not registered.
		local shown = {}
		for _, id in ipairs(off) do if id ~= "liminalScroll" and id ~= "nextStop" then shown[#shown + 1] = id end end
		emit({ off = shown, startsOff = startsOff, unknown = Fork.On("nobody-registered-this"), unknownStartsOff = Fork.StartsOff("nobody-registered-this"), count = #Fork.List() })"#,
	);
	// The ones with a setting of their own follow it: off by default as their setting is, or the setting's default.
	assert_eq!(out["off"], json!(["fastestXp", "handPicked", "killPing", "liveOrder", "rareDrops", "routeAdvice", "sessionLog", "skipSlow", "stepReorder", "stepReorderXp", "whileHereAim"]), "{out}");
	assert_eq!(out["unknown"], true);
	// With nothing saved, a switch starts off exactly when it reads off; an id nobody registered does not.
	let mut all_off: Vec<Value> = out["off"].as_array().unwrap().clone();
	all_off.extend(["liminalScroll", "nextStop"].iter().map(|id| json!(id)));
	all_off.sort_by_key(|v| v.as_str().unwrap().to_string());
	assert_eq!(out["startsOff"], json!(all_off), "{out}");
	assert_eq!(out["unknownStartsOff"], false);
	assert_eq!(out["count"], 63, "{out}");
}

#[test]
fn all_off_puts_every_feature_to_the_upstream_value_and_defaults_puts_them_back() {
	let out = run(
		"",
		r#"
		HopHopQuest.Set("behavior.stepReorder", true)
		HopHopQuest.Set("behavior.rareDrops", "hide")
		HopHopQuest.Set("qol.hideButtonsWithGuide", false)  -- a setting QoL registers: the test loads Core only
		local before = { Fork.On("stepReorder"), Fork.On("rareDrops"), Fork.On("hideButtonsWithGuide") }
		Fork.AllOff()
		local on = {}
		for _, s in ipairs(Fork.List()) do if Fork.On(s.id) then on[#on + 1] = s.id end end
		local mid = { rare = HopHopQuest.Get("behavior.rareDrops"), hide = HopHopQuest.Get("qol.hideButtonsWithGuide"), picks = HopHopQuest.Get("fork.routePicks") }
		Fork.Defaults()
		emit({ before = before, on = #on, mid = mid, rare = HopHopQuest.Get("behavior.rareDrops"), picks = HopHopQuest.Get("fork.routePicks") })"#,
	);
	assert_eq!(out["before"], json!([true, true, true]), "{out}");
	assert_eq!(out["on"], 0, "{out}");
	assert_eq!(out["mid"], json!({ "rare": "optional", "hide": true, "picks": false }), "{out}");
	assert_eq!(out["rare"], "optional");
	assert_eq!(out["picks"], true);
}

#[test]
fn with_place_by_quest_history_off_nothing_is_listed_as_skipped_earlier() {
	let on = run("", r#"E.SetGuide("test/low"); flush(); emit(snapshot())"#);
	let off = run("placementHistory = false", r#"E.SetGuide("test/low"); flush(); emit(snapshot())"#);
	assert_eq!(on["listed"], 1, "{on}");
	assert_eq!(off["listed"], 0, "{off}");
	assert!(off["at"].as_i64().unwrap() < on["at"].as_i64().unwrap(), "the guide holds at the open quest again: {on} {off}");
}

#[test]
fn with_placement_undo_and_sync_off_placement_marks_are_not_kept() {
	let on = run("", r#"E.SetGuide("test/low"); flush(); emit(snapshot())"#);
	let off = run("placementTools = false", r#"E.SetGuide("test/low"); flush(); emit(snapshot())"#);
	assert_eq!(on["at"], off["at"], "placement itself still places: {on} {off}");
	assert_eq!(on["line"], "Placed you at step 5: 1 step marked done, 1 quest skipped earlier.", "{on}");
	assert_eq!(off["line"], false, "{off}");
}

#[test]
fn with_place_again_while_you_play_off_a_new_zone_leaves_the_guide_where_it_was() {
	let script = r#"
		E.OpenTab("test/low", true); stub.advance(11)
		stub.world.complete({ 101 }); stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)
		stub.fire("ZONE_CHANGED_NEW_AREA"); stub.advance(1)
		emit(E.GetLiveStep())"#;
	let on = run_in("", "", script);
	let off = run_in("", "placeWhilePlaying = false", script);
	assert_ne!(on, off, "the new zone places the guide again only with the switch on: {on} {off}");
}

// Reset everything (#4111): from the reset test's played-to-step-8 guide.
const RESET_GUIDE: &str = r#"
HopHopQuest.RegisterGuide({
	id = "test/reset", pack = "test", title = "Reset", minLevel = 1, maxLevel = 30,
	steps = {
		{ title = "McBride", goals = { { t = "accept", quest = 7, title = "Kobold Camp Cleanup", npc = 197, map = 1429, x = 48.9, y = 41.6 } } },
		{ title = "Wolves", goals = { { t = "accept", quest = 33, title = "Wolves Across the Border", npc = 196, map = 1429, x = 40, y = 40 } } },
		{ title = "Walk", goals = { { t = "goto", map = 1429, x = 30, y = 30, text = "Walk" } } },
		{ title = "Kobolds", goals = { { t = "kill", target = "Kobold Vermin", npc = 6, count = 10, quest = 7, oi = 1, map = 1429, x = 47.6, y = 35.1 } } },
		{ title = "Back to McBride", goals = { { t = "turnin", quest = 7, title = "Kobold Camp Cleanup", npc = 197, map = 1429, x = 48.9, y = 41.6 } } },
		{ title = "Echo Ridge", goals = { { t = "accept", quest = 15, title = "Investigate Echo Ridge", npc = 197, map = 1429, x = 48.9, y = 41.6 } } },
		{ title = "Walk on", goals = { { t = "goto", map = 1429, x = 20, y = 20, text = "Walk on" } } },
		{ title = "Willem", goals = { { t = "accept", quest = 783, title = "A Threat Within", npc = 823, map = 1429, x = 48.2, y = 42.0 } } },
	},
})
"#;

#[test]
fn with_reset_everything_off_the_call_with_true_is_reset_from_here() {
	let saved = |fork: &str| format!(r#"HopHopQuestDB = {{ schema = 1, settings = {{ fork = {{ {fork} }} }} }}; HopHopQuestCharDB = {{ schema = 1, guide = "test/reset" }}"#);
	let script = r#"
		E = HopHopQuest.Engine
		function flush() stub.advance(0.25) end
		stub.login()
		stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)
		local w = stub.world
		w.accept(7, { 10 }); flush()
		E.Skip(); flush()
		E.ToggleGoal(3, 1); flush()
		w.progress(7, 1, 10); flush()
		w.turnIn(7); flush()
		E.Skip(); flush()
		E.ToggleGoal(7, 1); flush()
		E.ResetProgress(true); flush(); stub.advance(11)
		emit(E.GetLiveStep())"#;
	let go = |fork: &str| -> Value {
		emitted(&RunAddon {
			stubs: vec!["stub_world.lua"],
			before: WORLD.into(),
			addons: vec![Addon::files("HopHopQuest", &["Core/Core.xml"])],
			saved: vec![("HopHopQuest".into(), saved(fork))],
			script: [TEST_PACK, TEST_SOURCE, RESET_GUIDE, script].join("\n"),
			..Default::default()
		})
		.remove(0)
	};
	assert_eq!(go(""), 2, "Reset everything starts at the first quest the player can take");
	assert_eq!(go("resetEverything = false"), 6, "off, the same call is Reset from here: the guide stays where the quests put it");
}

#[test]
fn with_reset_everything_off_the_reset_command_is_reset_from_here() {
	let saved = |fork: &str| format!(r#"HopHopQuestDB = {{ schema = 1, settings = {{ fork = {{ {fork} }} }} }}; HopHopQuestCharDB = {{ schema = 1, guide = "test/reset" }}"#);
	let script = r#"
		E = HopHopQuest.Engine
		function flush() stub.advance(0.25) end
		stub.login()
		stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)
		local w = stub.world
		w.accept(7, { 10 }); flush()
		E.Skip(); flush()
		E.ToggleGoal(3, 1); flush()
		w.progress(7, 1, 10); flush()
		w.turnIn(7); flush()
		E.Skip(); flush()
		E.ToggleGoal(7, 1); flush()
		local said
		HopHopQuest.Print = function(msg) said = msg end
		SlashCmdList.HOPHOPQUEST("reset"); flush(); stub.advance(11)
		emit({ step = E.GetLiveStep(), said = said })"#;
	let go = |fork: &str| -> Value {
		emitted(&RunAddon {
			stubs: vec!["stub_world.lua"],
			before: WORLD.into(),
			addons: vec![Addon::files("HopHopQuest", &["Core/Core.xml"])],
			saved: vec![("HopHopQuest".into(), saved(fork))],
			script: [TEST_PACK, TEST_SOURCE, RESET_GUIDE, script].join("\n"),
			..Default::default()
		})
		.remove(0)
	};
	let on = go("");
	assert_eq!(on["step"], 2, "Reset everything starts at the first quest the player can take: {on}");
	assert!(on["said"].as_str().unwrap_or_default().starts_with("Cleared every tick, skip and saved step"), "{on}");
	let off = go("resetEverything = false");
	assert_eq!(off["step"], 6, "off, /ps reset is Reset from here: the guide stays where the quests put it: {off}");
	assert!(off["said"].as_str().unwrap_or_default().starts_with("Cleared ticks, skips and the step you were looking at"), "the line says what it did: {off}");
}

// A deathskip at level 11 (a level-5 character in the test of engine-die.rs).
#[test]
fn with_the_deathskip_cap_off_a_die_step_stays_open_above_level_10() {
	let guide = r#"
HopHopQuest.RegisterGuide({ id = "test/die", pack = "test", title = "Die", minLevel = 1, maxLevel = 30, steps = {
	{ title = "Deathskip", goals = { { t = "die", location = "Sen'jin Village", map = 1429, x = 57.2, y = 73.3, f = "e" } } },
	{ title = "Next", goals = { { t = "goto", map = 1429, x = 20, y = 20, label = "Town" } } },
} })
"#;
	let go = |fork: &str| -> Value {
		emitted(&RunAddon {
			stubs: vec!["stub_world.lua"],
			before: WORLD.into(),
			addons: vec![Addon::files("HopHopQuest", &["Core/Core.xml"])],
			saved: vec![(
				"HopHopQuest".into(),
				format!(r#"HopHopQuestDB = {{ schema = 1, settings = {{ behavior = {{ deathskips = true }}, fork = {{ {fork} }} }} }}; HopHopQuestCharDB = {{ schema = 1, guide = "test/die" }}"#),
			)],
			script: [TEST_PACK, TEST_SOURCE, guide, "E = HopHopQuest.Engine", "stub.login()", r#"stub.fire("QUEST_LOG_UPDATE"); stub.advance(1.1)"#, "emit(E.GetStepIndex())"].join("\n"),
			..Default::default()
		})
		.remove(0)
	};
	assert_eq!(go(""), 2, "level 20: the step passes");
	assert_eq!(go("deathskipCap = false"), 1, "off, deathskips run at any level");
}

#[test]
fn the_page_lists_the_route_switches_first_and_the_small_fixes_in_their_own_section() {
	let out = run(
		"",
		r#"
		local function ids(group)
			local out = {}
			for _, s in ipairs(Fork.List(group)) do out[#out + 1] = s.id end
			table.sort(out)
			return out
		end
		local groups = {}
		for _, g in ipairs(Fork.GROUPS) do groups[#groups + 1] = g.key end
		emit({ groups = groups, routing = ids("routing"), fixes = ids("fixes"), count = #Fork.List() })"#,
	);
	assert_eq!(out["groups"], json!(["routing", "fixes", "placement", "window"]), "{out}");
	assert_eq!(
		out["routing"],
		json!([
			"bestSettings",
			"betterWay",
			"campNearestFirst",
			"campPick",
			"campRelease",
			"fastestXp",
			"handPicked",
			"landSpeed",
			"liveOrder",
			"nextStop",
			"onTheWayList",
			"onTheWayToast",
			"partyLink",
			"partyOneRoute",
			"rareDrops",
			"routeAdvice",
			"sharedWork",
			"skipSlow",
			"stepReorder",
			"stepReorderXp",
			"whileHereAim",
			"worthIt"
		]),
		"{out}"
	);
	assert_eq!(
		out["fixes"],
		json!([
			"campOrder",
			"capitalHandins",
			"courseClaims",
			"deathskipCap",
			"followUps",
			"guideOrder",
			"holdOnFlights",
			"holdWhenBusy",
			"liminalScroll",
			"objectivesFirst",
			"passedWork",
			"questAnswers",
			"routePicks",
			"spellVerdict",
			"travelShown"
		]),
		"{out}"
	);
	assert_eq!(out["count"], 63, "{out}");
}
