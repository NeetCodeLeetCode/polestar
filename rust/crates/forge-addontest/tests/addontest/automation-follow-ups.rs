//! Follow-up pick-up (Core/FollowUps.lua): after a quest is handed in, the game opens the NPC's next window. When it
//! offers a follow-up of that quest that no guide takes, and the quest database says the character can take it now,
//! Automation accepts it instead of closing it (behavior.closeSkipped). Each rule is one test; `w.questDetail` after
//! the turn-in stands for the window the game opens, `stub.runTimers()` for the next frame.

use forge_addontest::{emitted, questdb::ADD_RECORDS_LUA, RunAddon, TEST_PACK, TEST_SOURCE};
use serde_json::{json, Value};

// A level-5 character at Northshire. 476 is handed in at NPC 2078; 483 is its follow-up (level 5, same NPC).
// Layout of a record: title, level, minLevel, races, classes, faction, start (NPC ids), finish, start item, pre.
const RECORDS: &str = r#"
AddRecords("quests", {
	[476] = { "The First Step", 5, 1, nil, nil, nil, { 2078 } },
	[483] = { "The Second Step", 5, 1, nil, nil, nil, { 2078 }, nil, nil, { 476 } },
	[484] = { "Too High", 9, 1, nil, nil, nil, { 2078 }, nil, nil, { 476 } },
	[485] = { "Elsewhere", 5, 1, nil, nil, nil, { 3100 }, nil, nil, { 476 } },
	[486] = { "Timed", 5, 1, nil, nil, nil, { 2078 }, nil, nil, { 476 }, nil, nil, nil, nil, nil, nil, nil, nil, nil, 300 },
	[487] = { "Unrelated", 5, 1, nil, nil, nil, { 2078 } },
})
HopHopQuest.QuestDB.SetMeta({})
-- The accept allow list asks the shared offer rule (Lookup.OfferBlock), which reads the Codex: each follow-up has a record.
local recs = {}
for _, id in ipairs({ 483, 484, 485, 486, 487 }) do recs[id] = { id = id, title = "Quest " .. id, level = 5, minLevel = 1, pre = { 476 } } end
HopHopQuest.Codex.Quest = function(id) return recs[id] end
"#;

fn guide() -> String {
	// The route hands in 476 and goes on at another NPC: it never takes 483 to 487.
	r#"
HopHopQuest.RegisterGuide({
	id = "test/follow", pack = "test", title = "Follow", minLevel = 1, maxLevel = 20,
	steps = {
		{ goals = { { t = "turnin", quest = 476, title = "The First Step" } } },
		{ goals = { { t = "accept", quest = 33, title = "Quest 33" } } },
	},
})"#
	.to_string()
}

const TAIL: &str = r#"
			local c = {}
			for i, x in ipairs(w.calls) do c[i] = table.concat({ tostring(x[1]), tostring(x[2]), tostring(x[3]) }, " ") end
			emit({ calls = c, open = w.frame and (w.frame.kind .. " " .. tostring(w.frame.questID)) or "none" })"#;

fn run(before: &str, script: &str) -> Value {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: format!("w = stub.world; w.addMap(1429, {{ name = \"Elwynn Forest\", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 }}); w.moveTo(1429, 48, 42); w.level = 5\n{before}"),
		addons: vec!["HopHopQuest".into()],
		script: [TEST_PACK, TEST_SOURCE, ADD_RECORDS_LUA, RECORDS, &guide(), "stub.login()", script, TAIL].join("\n"),
		..Default::default()
	})
	.remove(0)
}

fn l(items: &[&str]) -> Vec<String> {
	items.iter().map(|s| s.to_string()).collect()
}

// 476 is in the log and handed in at NPC 2078 through its progress window, in the script.
const IN_LOG: &str = "w.onQuest(476, {})";
const HAND_IN: &str = "w.questProgress(2078, 476)";

fn hand_in(rest: &str) -> String {
	format!("{HAND_IN}\n{rest}")
}

// The calls of the hand-in and then `extra`, and no window open.
fn closed_after(extra: &str) -> Value {
	let calls = [hand_in_calls(), l(&[extra])].concat();
	json!({ "calls": calls, "open": "none" })
}

fn hand_in_calls() -> Vec<String> {
	l(&["CompleteQuest 476 nil", "GetQuestReward 476 0"])
}

#[test]
fn the_follow_up_of_the_quest_handed_in_is_taken_where_the_player_stands() {
	let out = run(
		IN_LOG,
		&hand_in(
			r#"
			w.questDetail(2078, 483, { title = "The Second Step" })
			stub.runTimers()"#,
		),
	);
	assert_eq!(out, closed_after("AcceptQuest 483 nil"));
}

// Route advice must not call off course a quest this file took a moment ago (Engine.AdviceHold), and the accept allow list
// remembers the offer was HopHopQuest's own (AcceptAllow.Offered: Autopilot's off-guide rule, Core/OffGuide.lua, leaves it be).
#[test]
fn route_advice_says_nothing_about_a_quest_the_follow_up_took() {
	let out = emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: format!("w = stub.world; w.addMap(1429, {{ name = \"Elwynn Forest\", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 }}); w.moveTo(1429, 48, 42); w.level = 5\n{IN_LOG}"),
		addons: vec!["HopHopQuest".into()],
		script: [
			TEST_PACK,
			TEST_SOURCE,
			ADD_RECORDS_LUA,
			RECORDS,
			&guide(),
			"stub.login()",
			&hand_in(
				r#"
			w.questDetail(2078, 483, { title = "The Second Step" })
			stub.runTimers()
			emit({ took = HopHopQuest.FollowUps.Took(483), hold = HopHopQuest.Engine.AdviceHold(483) or "none", other = HopHopQuest.Engine.AdviceHold(999) or "none", offered = HopHopQuest.AcceptAllow.Offered(483) or "none" })"#,
			),
		]
		.join("\n"),
		..Default::default()
	});
	assert_eq!(out[0], json!({ "took": true, "hold": "follow-up", "other": "none", "offered": "followUp" }), "{out:?}");
}

#[test]
fn a_follow_up_above_the_characters_level_is_closed_as_before() {
	let out = run(
		IN_LOG,
		&hand_in(
			r#"
			w.questDetail(2078, 484, { title = "Too High" })
			stub.runTimers()"#,
		),
	);
	assert_eq!(out, closed_after("CloseQuest 484 nil"));
}

// The follow-up asks the Quest Room's rule (RoutePlan.Verdict) before it takes a quest the route will drop: poor work
// (low or middling XP, a rare drop, grey) and a dungeon's quest are closed, good or unmeasured work is taken as before.
#[test]
fn a_follow_up_the_quest_room_would_offer_to_abandon_is_closed_not_taken() {
	for (name, setup) in [
		("low", r#"HopHopQuest.RoutePlan.Worth = function() return "low", "Low XP for the walk", 20 end"#),
		("rare", r#"HopHopQuest.RoutePlan.Worth = function() return "rare", "Rare drop, slow", 20 end"#),
		("middling", r#"HopHopQuest.RoutePlan.Worth = function() return "mid", nil, 300 end"#),
		("dungeon", r#"HopHopQuest.Dungeons = HopHopQuest.Dungeons or {}; HopHopQuest.Dungeons.QuestMark = function() return { key = "shadowfang" } end"#),
	] {
		let out = run(
			IN_LOG,
			&hand_in(&format!(
				r#"
			{setup}
			w.questDetail(2078, 483, {{ title = "The Second Step" }})
			stub.runTimers()"#
			)),
		);
		assert_eq!(out, closed_after("CloseQuest 483 nil"), "{name}: {out}");
	}
}

#[test]
fn a_follow_up_that_measures_as_good_xp_is_still_taken() {
	let out = run(
		IN_LOG,
		&hand_in(
			r#"
			HopHopQuest.RoutePlan.Worth = function() return "good", "Good XP: worth keeping", 900 end
			w.questDetail(2078, 483, { title = "The Second Step" })
			stub.runTimers()"#,
		),
	);
	assert_eq!(out, closed_after("AcceptQuest 483 nil"));
}

#[test]
fn a_timed_follow_up_and_one_another_npc_starts_are_closed_as_before() {
	for q in [486, 485] {
		let out = run(
			IN_LOG,
			&hand_in(&format!(
				r#"
			w.questDetail(2078, {q}, {{ title = "Quest {q}" }})
			stub.runTimers()"#
			)),
		);
		assert_eq!(out, closed_after(&format!("CloseQuest {q} nil")), "quest {q}");
	}
}

#[test]
fn a_quest_that_does_not_follow_the_one_handed_in_is_closed_as_before() {
	let out = run(
		IN_LOG,
		&hand_in(
			r#"
			w.questDetail(2078, 487, { title = "Unrelated" })
			stub.runTimers()"#,
		),
	);
	assert_eq!(out, closed_after("CloseQuest 487 nil"));
}

#[test]
fn a_window_the_player_opens_long_after_the_hand_in_is_left_alone() {
	let out = run(
		IN_LOG,
		&hand_in(
			r#"
			stub.advance(20)
			w.questDetail(2078, 483, { title = "The Second Step" })
			stub.runTimers()"#,
		),
	);
	assert_eq!(out["calls"], json!(hand_in_calls()));
	assert_eq!(out["open"], "detail 483");
}

#[test]
fn with_auto_accept_off_the_follow_up_stays_open_for_the_player() {
	let out = run(
		IN_LOG,
		&hand_in(
			r#"
			HopHopQuest.Set("behavior.autoAccept", false)
			w.questDetail(2078, 483, { title = "The Second Step" })
			stub.runTimers()"#,
		),
	);
	assert_eq!(out["open"], "detail 483");
}

#[test]
fn the_feature_switch_turns_it_off() {
	let out = run(
		IN_LOG,
		&hand_in(
			r#"
			HopHopQuest.Set("fork.followUps", false)
			w.questDetail(2078, 483, { title = "The Second Step" })
			stub.runTimers()"#,
		),
	);
	assert_eq!(out, closed_after("CloseQuest 483 nil"));
}

#[test]
fn nothing_is_taken_while_free_mode_is_the_open_guide() {
	// The open guide stands for Free mode's (its folder is not loaded here): Free.IsGuide says it is.
	let out = run(
		IN_LOG,
		&hand_in(
			r#"
			HopHopQuest.Free.IsGuide = function(id) return id == "test/follow" end
			w.questDetail(2078, 483, { title = "The Second Step" })
			stub.runTimers()"#,
		),
	);
	assert!(!out["calls"].as_array().unwrap().iter().any(|c| c == "AcceptQuest 483 nil"), "{out}");
}

#[test]
fn the_line_that_says_a_follow_up_was_taken_follows_the_chat_messages_switch() {
	let out = run(
		"",
		r#"
		stub.messages = {}
		HopHopQuest.FollowUps.Tell(483, "The Second Step")
		local on = #stub.messages
		HopHopQuest.Set("ui.chatMessages", false)
		stub.messages = {}
		HopHopQuest.FollowUps.Tell(484, "Too High")
		emit({ on = on, off = #stub.messages })"#,
	);
	assert_eq!(out, json!({ "on": 1, "off": 0 }));
}

// The follow-up is a feed of the accept allow list (Core/AcceptAllow.lua): its shared gate and the shared offer rule
// (Lookup.OfferBlock, from the Codex) apply to it as to every other feed.
#[test]
fn a_follow_up_the_player_skipped_by_hand_is_closed_not_taken() {
	let out = run(
		IN_LOG,
		&hand_in(
			r#"
			HopHopQuest.CharState().skippedQuests = { [483] = true }
			w.questDetail(2078, 483, { title = "The Second Step" })
			stub.runTimers()"#,
		),
	);
	assert_eq!(out, closed_after("CloseQuest 483 nil"));
}

#[test]
fn a_follow_up_the_codex_has_no_record_of_is_closed_not_taken() {
	let out = run(
		IN_LOG,
		&hand_in(
			r#"
			HopHopQuest.Codex.Quest = function() return nil end
			w.questDetail(2078, 483, { title = "The Second Step" })
			stub.runTimers()"#,
		),
	);
	assert_eq!(out, closed_after("CloseQuest 483 nil"));
}
