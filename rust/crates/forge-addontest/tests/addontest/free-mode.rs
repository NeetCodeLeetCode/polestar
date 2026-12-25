//! Free mode (#3701, addon/HopHopQuest/Lookup/Free.lua): the character's own quest log as a guide in a tab of its own,
//! the quests in the order of the pick rule (balanced, the default; nearest first; or most XP a minute first), a
//! pinned quest first, a quest left out not listed, a zone hint when the log has nothing near, and the way back to the
//! guide the player came from. Balanced's order and its why line (HopHopQuest_FreeMode/Order.lua): a stop shared by
//! several quests, a quest started and a hand-in stop for several quests come first, and the first holds while the
//! player walks.
//! The cases grew from AreChen's prototype's (#4104): objective progress moving the arrow on, and handing the arrow
//! back to the guide.
//!
//! The Codex is the synthetic tests/fixtures/codex/free-mode.json: a Human Warrior at level 20 at Marshal Hale's
//! camp (map 9001, 50,50; a map is 2,000 yards across, so a map percent is 20 yards), with
//!   7001 Gnoll Trouble         kill 5 Ridge Gnolls, 100 yd east; Hale takes it back (1,200 XP)
//!   7002 Boar Hunt             4 Boar Tusks (60%) from the Hill Boars, 400 yd west; Ranger Ilse (2,400 XP)
//!   7003 Lurkers in the Marsh  6 Marsh Lurkers, 1,000 yd north-west (900 XP)
//!   7004 Ogre Menace           level 26: 3 Highland Ogres right beside the camp (3,000 XP)
//!   7005 Gnoll Ears            6 Gnoll Ears, 8% from the Ridge Gnolls (1,100 XP)
//!   7006 Rat Problem           kill 5 Field Rats, 80 yd west; Hale (1,200 XP)
//!   7007 Gnoll Bounty          kill 3 Ridge Gnolls; Hale (900 XP)
//!   7008 Snare Check, 7009 Tusk Tally   a Hill Boar each; Ranger Ilse (900 and 1,000 XP)
//! (7006-7009 start from a letter, so no zone hint counts them),
//! and quests to take: 7110 at Marshal Hale; four in Merrow Fields (map 9002), three of them around Scout Merrow;
//! one there for the Horde, one done, one too high, one behind a prerequisite not done; and five at Field Captain
//! Brandt (map 9001, 30,70) that no recording has shown on Forever (the Codex's unseen, #5061).

use forge_addontest::codex::{fixture, write_codex_pack, CodexOpts, CodexPack};
use forge_addontest::{emitted, text, truthy, Addon, RunAddon};
use serde_json::{json, Value};

thread_local! {
	static PACK: CodexPack = write_codex_pack(&fixture("free-mode.json"), &CodexOpts::default());
}

const CORE: &[&str] = &["Core/Core.xml", "Theme/Theme.xml", "Lookup/Lookup.xml"];

fn maps() -> String {
	let codex = fixture("free-mode.json");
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

// Helpers the scripts share: the quests as the log takes them, the step titles in order, the live step's.
const HELPERS: &str = r#"
local E, F = HopHopQuest.Engine, HopHopQuest.Free
local Q = {
	[7001] = { { text = "Ridge Gnoll slain: 0/5", required = 5 } },
	[7002] = { { text = "Boar Tusk: 0/4", required = 4, type = "item" } },
	[7003] = { { text = "Marsh Lurker slain: 0/6", required = 6 } },
	[7004] = { { text = "Highland Ogre slain: 0/3", required = 3 } },
	[7005] = { { text = "Gnoll Ear: 0/6", required = 6, type = "item" } },
	[7006] = { { text = "Field Rat slain: 0/5", required = 5 } },
	[7007] = { { text = "Ridge Gnoll slain: 0/3", required = 3 } },
	[7008] = { { text = "Hill Boar slain: 0/1", required = 1 } },
	[7009] = { { text = "Hill Boar slain: 0/1", required = 1 } },
}
local TITLE = { [7001] = "Gnoll Trouble", [7002] = "Boar Hunt", [7003] = "Lurkers in the Marsh", [7004] = "Ogre Menace", [7005] = "Gnoll Ears",
	[7006] = "Rat Problem", [7007] = "Gnoll Bounty", [7008] = "Snare Check", [7009] = "Tusk Tally" }
local function take(...)
	for _, q in ipairs({ ... }) do w.accept(q, Q[q], TITLE[q]) end
	stub.advance(1)
end
local function titles()
	local out = {}
	for i = 1, E.GetStepCount() do out[i] = E.GetStepView(i).title end
	return out
end
local function live()
	local i = E.GetStepIndex()
	return i and E.GetStepView(i).title or nil
end
local function label()
	local wp = E.GetWaypoint()
	return wp and wp.label or nil
end
"#;

struct Opts {
	files: Option<&'static [&'static str]>,
	saved: Option<&'static str>,
	setup: &'static str,
}

impl Default for Opts {
	fn default() -> Opts {
		Opts { files: Some(CORE), saved: None, setup: "" }
	}
}

fn run_with(script: &str, o: &Opts) -> Vec<Value> {
	run_pack(&PACK.with(|p| p.stub_lua.clone()), script, o)
}

fn run_pack(pack: &str, script: &str, o: &Opts) -> Vec<Value> {
	let before = format!(
		"{pack}\nlocal w = stub.world\n{}\nw.level, w.race, w.raceName, w.faction = 20, \"Human\", \"Human\", \"Alliance\"\nw.class, w.className = \"WARRIOR\", \"Warrior\"\nw.moveTo(9001, 50, 50)\n{}",
		maps(),
		o.setup
	);
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before,
		addons: vec![match o.files {
			Some(files) => Addon::files("HopHopQuest", files),
			None => Addon::name("HopHopQuest"),
		}],
		saved: o.saved.map(|s| ("HopHopQuest".to_string(), s.to_string())).into_iter().collect(),
		login: true,
		script: format!("{HELPERS}{script}"),
	})
}

fn run(script: &str) -> Vec<Value> {
	run_with(script, &Opts::default())
}

// With every file of the addon: the walks are the walking planner's seconds, as in a player's client and in the
// scenarios (the Lookup files alone measure straight lines).
fn run_whole(script: &str) -> Vec<Value> {
	run_with(script, &Opts { files: None, ..Opts::default() })
}

fn strs(v: &Value) -> Vec<String> {
	v.as_array().unwrap().iter().map(|s| text(s).to_string()).collect()
}

#[test]
fn the_arrow_takes_the_nearest_quest_then_the_next_once_it_is_handed_in() {
	let out = run(r#"
HopHopQuest.Set("free.pick", "near")
take(7001, 7002, 7003)
assert(F.Start())
stub.advance(1)
emit({ guide = E.GetGuide().id, titles = titles(), live = live(), label = label() })
-- Its kills done: the hand-in at Marshal Hale, two steps from here, before anything else.
w.progress(7001, 1, 5)
stub.advance(1)
emit({ titles = titles(), live = live(), label = label() })
w.turnIn(7001)
stub.advance(1)
emit({ titles = titles(), live = live(), label = label() })
"#);
	assert_eq!(text(&out[0]["guide"]), "lookup/free/log");
	assert_eq!(strs(&out[0]["titles"]), ["Gnoll Trouble", "Boar Hunt", "Lurkers in the Marsh"]);
	assert_eq!(text(&out[0]["live"]), "Gnoll Trouble");
	assert_eq!(text(&out[0]["label"]), "Kill Ridge Gnoll");
	assert_eq!(text(&out[1]["live"]), "Gnoll Trouble");
	assert_eq!(text(&out[1]["label"]), "Turn in \u{201c}Gnoll Trouble\u{201d}");
	assert_eq!(strs(&out[2]["titles"]), ["Boar Hunt", "Lurkers in the Marsh"]);
	assert_eq!(text(&out[2]["live"]), "Boar Hunt");
}

#[test]
fn most_xp_a_minute_puts_the_better_paying_quest_first_and_says_its_rate() {
	let out = run(r#"
take(7001, 7002, 7003)
HopHopQuest.Set("free.pick", "xp")
assert(F.Start())
stub.advance(1)
emit({ titles = titles(), note = E.GetStepView(1).note })
HopHopQuest.Set("free.pick", "near")
stub.advance(1)
emit({ titles = titles() })
"#);
	// Boar Hunt: 2,400 XP over about 57 s of walking and 239 s of work (4 tusks at 56 s, the item's time at levels
	// 20-29), ahead of Gnoll Trouble's 1,200 over 209 s.
	assert_eq!(strs(&out[0]["titles"])[0], "Boar Hunt");
	assert!(text(&out[0]["note"]).starts_with("About "), "{}", out[0]["note"]);
	assert!(text(&out[0]["note"]).contains("XP a minute"), "{}", out[0]["note"]);
	assert_eq!(strs(&out[1]["titles"])[0], "Gnoll Trouble");
}

#[test]
fn a_higher_level_quest_is_not_withheld_from_the_order() {
	let out = run(r#"
take(7004, 7002)
assert(F.Start())
stub.advance(1)
emit({ titles = titles() })
"#);
	assert_eq!(strs(&out[0]["titles"]), ["Ogre Menace", "Boar Hunt"]);
}

#[test]
fn a_pinned_quest_comes_first_and_a_left_out_one_goes_until_it_leaves_the_log() {
	let out = run(r#"
HopHopQuest.Set("free.pick", "near")
take(7001, 7002, 7003)
assert(F.Start())
stub.advance(1)
F.Pin(7003, true)
stub.advance(1)
emit({ titles = titles(), live = live(), pinned = F.Pinned() })
F.Pin(7003, false)
F.LeaveOut(7001, true)
stub.advance(1)
emit({ titles = titles(), out = F.LeftOut(), saved = HopHopQuestCharDB.free.out[7001] == true })
-- Abandoned, it takes its "left out" with it; taken again, it is listed.
w.abandon(7001)
stub.advance(1)
take(7001)
stub.advance(1)
emit({ titles = titles(), out = F.LeftOut() })
"#);
	assert_eq!(strs(&out[0]["titles"])[0], "Lurkers in the Marsh");
	assert_eq!(text(&out[0]["live"]), "Lurkers in the Marsh");
	assert_eq!(out[0]["pinned"], 7003);
	assert_eq!(strs(&out[1]["titles"]), ["Boar Hunt", "Lurkers in the Marsh"]);
	assert_eq!(out[1]["out"], serde_json::json!([7001]));
	assert!(truthy(&out[1]["saved"]));
	assert_eq!(strs(&out[2]["titles"])[0], "Gnoll Trouble");
	assert!(out[2]["out"].as_array().is_none_or(|a| a.is_empty()), "{}", out[2]["out"]);
}

#[test]
fn the_first_quest_holds_against_a_small_move_and_gives_way_to_a_clear_one() {
	// Nearest first: Gnoll Trouble's gnolls 100 yd east, Boar Hunt's boars 400 yd west. 160 yd west the boars are
	// 20 yd nearer than the gnolls: too little to move the arrow off them. Standing by the boars, they come first.
	let out = run(r#"
HopHopQuest.Set("free.pick", "near")
take(7001, 7002)
assert(F.Start())
stub.advance(1)
local first = titles()[1]
w.moveTo(9001, 42, 50)
F.Plan(true)
stub.advance(1)
local small = titles()[1]
w.moveTo(9001, 31, 50)
F.Plan(true)
stub.advance(1)
emit({ first = first, small = small, far = titles()[1] })
"#);
	assert_eq!(text(&out[0]["first"]), "Gnoll Trouble");
	assert_eq!(text(&out[0]["small"]), "Gnoll Trouble");
	assert_eq!(text(&out[0]["far"]), "Boar Hunt");
}

#[test]
fn hand_ins_carry_their_xp_and_a_rare_drop_says_so() {
	let out = run(r#"
take(7005, 7002)
assert(F.Start())
stub.advance(1)
local lines = {}
for i = 1, E.GetStepCount() do
	for _, g in ipairs(E.GetStepView(i).goals) do
		lines[#lines + 1] = { step = E.GetStepView(i).title, t = g.t, note = g.note, xp = g.rewards and g.rewards.xp }
	end
end
emit(lines)
HopHopQuest.Set("free.details", false)
stub.advance(1)
local v = E.GetStepView(1)
emit({ note = v.goals[1].note, xp = v.goals[#v.goals].rewards })
"#);
	let lines = out[0].as_array().unwrap();
	let ear = lines.iter().find(|l| text(&l["step"]) == "Gnoll Ears" && text(&l["t"]) == "collect").unwrap();
	assert_eq!(text(&ear["note"]), "Low drop rate: 8%");
	let tusk = lines.iter().find(|l| text(&l["step"]) == "Boar Hunt" && text(&l["t"]) == "collect").unwrap();
	assert!(tusk["note"].is_null(), "{}", tusk["note"]);
	let hale = lines.iter().find(|l| text(&l["step"]) == "Gnoll Ears" && text(&l["t"]) == "turnin").unwrap();
	assert_eq!(hale["xp"], 1100);
	let ilse = lines.iter().find(|l| text(&l["step"]) == "Boar Hunt" && text(&l["t"]) == "turnin").unwrap();
	assert_eq!(ilse["xp"], 2400);
	assert!(out[1]["note"].is_null());
	assert!(out[1]["xp"].is_null());
}

#[test]
fn an_empty_log_leads_to_the_zone_with_the_most_quests_for_the_level() {
	// Away from Marshal Hale's camp, his five quests (7001-7003, 7005, 7110), nearer, beat Merrow Fields' four.
	let out = run(r#"
w.moveTo(9001, 10, 90)
stub.advance(1)
assert(F.Start())
stub.advance(2)
local v = E.GetStepView(1)
local wp = E.GetWaypoint()
emit({ title = v.title, note = v.note, map = wp and wp.map, x = wp and wp.x, y = wp and wp.y })
"#);
	assert_eq!(text(&out[0]["title"]), "Quests for your level");
	assert_eq!(out[0]["map"], 9001);
	assert_eq!(out[0]["x"], 50);
	assert_eq!(out[0]["y"], 52);
	assert_eq!(text(&out[0]["note"]), "5 quests for your level, all here.");
}

#[test]
fn the_zone_hint_counts_only_quests_this_character_can_take_now() {
	// Hale's quests done: Merrow Fields' Scout Merrow, Farmer Oake and Warden Pell, and Hunter Vann across the
	// fields; not the Horde's, the one done, the one too high nor the one behind its prerequisite.
	let out = run_with(
		r#"
w.moveTo(9001, 10, 90)
stub.advance(1)
assert(F.Start())
stub.advance(2)
local v = E.GetStepView(1)
local wp = E.GetWaypoint()
emit({ title = v.title, note = v.note, map = wp and wp.map, x = wp and wp.x, y = wp and wp.y })
"#,
		&Opts { setup: "w.complete({ 7001, 7002, 7003, 7004, 7005, 7106, 7110 })", ..Default::default() },
	);
	assert_eq!(text(&out[0]["title"]), "Quests for your level");
	assert_eq!(out[0]["map"], 9002);
	assert_eq!(out[0]["x"], 60);
	assert_eq!(out[0]["y"], 40);
	assert_eq!(text(&out[0]["note"]), "4 quests for your level, 3 of them here.");
}

#[test]
fn the_zone_hint_leaves_out_quests_never_seen_on_forever_5061() {
	// Field Captain Palandar's Nightmare Incursion missions (#5061): the data gives him quests nobody has met him
	// for, and the hint sent the player to him in Duskwood. Brandt's five unseen missions, nearer than Merrow
	// Fields, are no quests for the level: the hint still leads to Merrow's.
	let out = run_with(
		r#"
w.moveTo(9001, 10, 90)
stub.advance(1)
assert(F.Start())
stub.advance(2)
local v = E.GetStepView(1)
local wp = E.GetWaypoint()
emit({ title = v.title, note = v.note, map = wp and wp.map, x = wp and wp.x, y = wp and wp.y })
"#,
		&Opts { setup: "w.complete({ 7001, 7002, 7003, 7004, 7005, 7106, 7110 })", ..Default::default() },
	);
	assert_eq!(text(&out[0]["title"]), "Quests for your level");
	assert_eq!(out[0]["map"], 9002);
	assert_eq!(text(&out[0]["note"]), "4 quests for your level, 3 of them here.");
}

#[test]
fn no_zone_hint_while_the_player_stands_at_givers_with_quests_to_take() {
	let out = run(r#"
assert(F.Start())
stub.advance(2)
emit({ count = E.GetStepCount(), live = E.GetStepIndex(), title = E.GetStepView(1).title })
"#);
	assert_eq!(out[0]["count"], 1);
	assert!(out[0]["live"].is_null());
	assert_eq!(text(&out[0]["title"]), "Free mode");
}

#[test]
fn a_far_quest_leads_with_no_zone_hint_before_it() {
	let out = run_with(
		r#"
w.moveTo(9001, 95, 95)
stub.advance(1)
take(7003)
assert(F.Start())
stub.advance(2)
emit({ titles = titles(), live = live() })
"#,
		&Opts { setup: "w.complete({ 7001, 7002, 7004, 7005, 7106, 7110 })", ..Default::default() },
	);
	// Lurkers in the Marsh is about 2,260 yards off (over five minutes): still the player's own quest first, the
	// arrow's journey taking them there; the hint walk is only for a log with nothing to lead to.
	assert_eq!(strs(&out[0]["titles"]), ["Lurkers in the Marsh"]);
	assert_eq!(text(&out[0]["live"]), "Lurkers in the Marsh");
}

#[test]
fn return_to_guide_hands_the_arrow_back_to_the_tab_it_came_from() {
	let out = run(r#"
HopHopQuest.RegisterPack({ addon = "HopHopQuest_Test", id = "test", format = 1, title = "Test", author = "Test", version = "1", license = "MIT" })
assert(HopHopQuest.RegisterGuide({ id = "test/route", pack = "test", title = "Route", minLevel = 1, maxLevel = 60, steps = {
	{ title = "Go west", goals = { { t = "goto", map = 9001, x = 10, y = 90, text = "West camp" } } },
} }))
E.SetGuide("test/route")
take(7001)
local before = label()
assert(F.Start())
stub.advance(1)
local tabs = {}
for i, t in ipairs(E.GetTabs()) do tabs[i] = t.guideId end
emit({ before = before, guide = E.GetGuide().id, tabs = tabs, label = label(), back = F.ReturnTitle(), on = F.IsOn() })
F.Stop()
stub.advance(1)
tabs = {}
for i, t in ipairs(E.GetTabs()) do tabs[i] = t.guideId end
emit({ guide = E.GetGuide().id, tabs = tabs, label = label(), on = F.IsOn() })
"#);
	assert_eq!(text(&out[0]["before"]), "Go to West camp");
	assert_eq!(text(&out[0]["guide"]), "lookup/free/log");
	assert_eq!(strs(&out[0]["tabs"]), ["test/route", "lookup/free/log"]);
	assert_eq!(text(&out[0]["label"]), "Kill Ridge Gnoll");
	assert_eq!(text(&out[0]["back"]), "Route");
	assert_eq!(text(&out[1]["guide"]), "test/route");
	assert_eq!(strs(&out[1]["tabs"]), ["test/route"]);
	assert_eq!(text(&out[1]["label"]), "Go to West camp");
	assert!(!truthy(&out[1]["on"]));
}

// Started from the hand-in route's tab, the way back once read "Return to Hand in your finished quests". The way
// back is the last guide of a pack the player had in front; a tab HopHopQuest builds (the hand-in route, a dungeon's
// pick-up run, a Lookup guide) is never one. With only those open there is no guide to go back to: the menu's Turn
// off Free mode says so in its tooltip.
#[test]
fn the_way_back_is_the_last_guide_of_a_pack_never_the_hand_in_route() {
	let out = run(r#"
HopHopQuest.RegisterPack({ addon = "HopHopQuest_Test", id = "test", format = 1, title = "Test", author = "Test", version = "1", license = "MIT" })
assert(HopHopQuest.RegisterGuide({ id = "test/route", pack = "test", title = "Route", minLevel = 1, maxLevel = 60, steps = {
	{ title = "Go west", goals = { { t = "goto", map = 9001, x = 10, y = 90, text = "West camp" } } },
} }))
E.SetGuide("test/route")
take(7001, 7002)
w.progress(7001, 1, 5)
w.progress(7002, 1, 4)
stub.advance(1)
assert(HopHopQuest.Handins.Start())
stub.advance(1)
local handin = E.GetGuide().id
assert(F.Start())
stub.advance(1)
local first = { from = handin, back = F.ReturnTitle(), saved = HopHopQuest.CharState().free.from }
F.Stop()
stub.advance(1)
first.after = E.GetGuide().id
-- The pack's guide closed: only the hand-in route is left, so no way back is named.
for i, t in ipairs(E.GetTabs()) do if t.guideId == "test/route" then E.CloseTab(i, true) end end
stub.advance(1)
assert(F.Start())
stub.advance(1)
local menu, tips = {}, {}
for _, it in ipairs(F.MenuItems()) do menu[#menu + 1] = it.text; tips[#tips + 1] = it.tip or "" end
emit({ first = first, back = F.ReturnTitle() or false, menu = menu, tips = tips })
"#);
	let o = &out[0];
	assert_eq!(text(&o["first"]["from"]), "lookup/carried/log", "started from the hand-in route's tab");
	assert_eq!(text(&o["first"]["back"]), "Route", "the way back names the leveling guide, not the hand-in route");
	assert_eq!(text(&o["first"]["saved"]), "test/route");
	assert_eq!(text(&o["first"]["after"]), "test/route", "Stop hands the arrow back to it");
	assert_eq!(o["back"], false);
	assert_eq!(strs(&o["menu"])[1], "Turn off Free mode", "the action, never a guide's name");
	assert_eq!(strs(&o["tips"])[1], "Leaves you with no guide open: pick one under Guides.", "no guide to go back to");
}

#[test]
fn a_saved_free_mode_tab_comes_back_after_a_reload_and_fills_once_the_log_is_read() {
	let out = run_with(
		r#"
stub.advance(1)
local first = { on = F.IsOn(), guide = E.GetGuide() and E.GetGuide().id, count = E.GetStepCount() }
take(7001, 7002)
stub.advance(1)
emit({ first = first, titles = titles(), live = live() })
"#,
		&Opts { saved: Some(r#"HopHopQuestCharDB = { tabs = { "lookup/free/log" }, activeTab = 1, guide = "lookup/free/log" }"#), ..Default::default() },
	);
	assert!(truthy(&out[0]["first"]["on"]));
	assert_eq!(text(&out[0]["first"]["guide"]), "lookup/free/log");
	assert_eq!(strs(&out[0]["titles"]), ["Gnoll Trouble", "Boar Hunt"]);
	assert_eq!(text(&out[0]["live"]), "Gnoll Trouble");
}

#[test]
fn the_guide_window_says_free_mode_once_puts_why_on_the_step_and_keeps_the_way_back_and_the_order_in_its_menu() {
	// The whole addon: the empty window's link; on start one line saying Free mode is on (no links), gone once
	// closed until the next start; why the first quest is first as one line under the step's header; the menu's
	// Turn on / Turn off (the guide it goes back to in its tooltip) and the two orders; a quest line's
	// right-click rows (pin, leave out; no Skip, which skips the quest in every guide).
	let out = run_with(
		r#"
stub.advance(2)
HopHopQuest.Set("free.pick", "balanced") -- the order whose why line this reads; it is not in the menu
local GF = HopHopQuest.UI.GuideFrame
HopHopQuest.RegisterPack({ addon = "HopHopQuest_Test", id = "test", format = 1, title = "Test", author = "Test", version = "1", license = "MIT" })
assert(HopHopQuest.RegisterGuide({ id = "test/route", pack = "test", title = "Route", minLevel = 1, maxLevel = 60, steps = {
	{ title = "Go west", goals = { { t = "goto", map = 9001, x = 10, y = 90, text = "West camp" } } },
} }))
E.SetGuide("test/route")
take(7001)
local menuOff = {}
for _, it in ipairs(F.MenuItems()) do menuOff[#menuOff + 1] = it.text end
local rowsOff = F.RowItems(7001)
assert(F.Start())
stub.advance(1)
GF.Refill()
local view = E.GetStepView(E.GetStepIndex())
local why = { chosen = view.chosen, shown = GF.parts.person.Why:IsShown() and GF.parts.person.Why:GetText() or false }
local menuOn, rowsOn, tipOff = {}, {}, nil
for _, it in ipairs(F.MenuItems()) do
	menuOn[#menuOn + 1] = it.text
	if it.checked then menuOn[#menuOn] = it.text .. " (checked)" end
	if it.text == "Turn off Free mode" then tipOff = it.tip end
end
for _, it in ipairs(F.RowItems(7001) or {}) do rowsOn[#rowsOn + 1] = it.text end
F.Stop()
stub.advance(1)
local after = E.GetGuide().id
assert(F.Start())
stub.advance(1)
F.MenuItems()[4].onClick()
local picked = { F.Pick() }
for _, it in ipairs(F.MenuItems()) do if it.checked then picked[#picked + 1] = it.text end end
emit({ menuOff = menuOff, rowsOff = rowsOff, why = why, menuOn = menuOn, tipOff = tipOff, rowsOn = rowsOn, after = after, picked = picked })
"#,
		&Opts { files: None, ..Default::default() },
	);
	let o = &out[0];
	assert_eq!(strs(&o["menuOff"]), ["Turn on Free mode"], "the action it takes");
	assert!(o["rowsOff"].is_null());
	assert_eq!(text(&o["why"]["chosen"]), "Why first: nearest \u{b7} most XP for the trip");
	assert_eq!(o["why"]["shown"], o["why"]["chosen"], "one dim line under the step's header");
	assert_eq!(strs(&o["menuOn"]), ["Free mode settings", "Turn off Free mode", "Order: nearest first", "Order: most XP a minute first"]);
	assert_eq!(text(&o["tipOff"]), "Takes you back to Route", "the guide it goes back to, in its tooltip");
	assert!(o["checked"].as_array().is_none_or(|a| a.is_empty()), "the hidden order is no row to check: {}", o["checked"]);
	assert_eq!(strs(&o["rowsOn"]), ["Pin to the top", "Leave out of Free mode"]);
	assert_eq!(text(&o["after"]), "test/route");
	assert_eq!(strs(&o["picked"]), ["xp", "Order: most XP a minute first"], "a click on an order's row takes it and checks it");
}

// The empty guide window in Free mode (nothing in the log to lead to): Turn off Free mode, which goes back to the guide
// the player came from (named on the line above it, never on the button), and Choose a guide.
#[test]
fn the_empty_free_mode_window_turns_it_off_back_to_the_guide_it_names_on_its_line() {
	let out = run_with(
		r#"
stub.advance(2)
local GF = HopHopQuest.UI.GuideFrame
HopHopQuest.RegisterPack({ addon = "HopHopQuest_Test", id = "test", format = 1, title = "Test", author = "Test", version = "1", license = "MIT" })
assert(HopHopQuest.RegisterGuide({ id = "test/route", pack = "test", title = "Route", minLevel = 1, maxLevel = 60, steps = {
	{ title = "Go west", goals = { { t = "goto", map = 9001, x = 10, y = 90, text = "West camp" } } },
} }))
E.SetGuide("test/route")
-- No zone hint either: the log holds nothing to lead to.
HopHopQuest.Set("free.hints", false)
stub.advance(1)
assert(F.Start())
stub.advance(1)
GF.Refill()
local e = GF.parts.empty
local got = { shown = e:IsShown(), title = e.Title:GetText(), text = e.Text:GetText(), primary = e.Primary.Label:GetText(),
	secondary = e.Secondary:IsShown() and e.Secondary.Label:GetText() or false }
e.Primary.psAction()
stub.advance(1)
got.after, got.on = E.GetGuide().id, F.IsOn()
emit(got)
"#,
		&Opts { files: None, ..Default::default() },
	);
	let o = &out[0];
	assert_eq!(o["shown"], true);
	assert_eq!(text(&o["title"]), "No quests to lead to");
	let line = text(&o["text"]);
	assert!(line.starts_with("Pick up quests and Free mode leads you to them.\nTakes you back to "), "{line}");
	assert!(line.contains("Route"), "the guide turning it off goes back to: {line}");
	assert_eq!(text(&o["primary"]), "Turn off Free mode", "the action, never Back to <guide>");
	assert_eq!(text(&o["secondary"]), "Choose a guide");
	assert_eq!(text(&o["after"]), "test/route", "Turn off hands the arrow back");
	assert!(!truthy(&o["on"]));
}

#[test]
fn hophopquest_free_toggles_it_and_sets_the_order() {
	let out = run(r#"
take(7001, 7002)
SlashCmdList.HOPHOPQUEST("free xp")
local xp = HopHopQuest.Get("free.pick")
SlashCmdList.HOPHOPQUEST("free")
stub.advance(1)
local on, first = F.IsOn(), titles()[1]
SlashCmdList.HOPHOPQUEST("free nearest")
local near = HopHopQuest.Get("free.pick")
SlashCmdList.HOPHOPQUEST("free balanced")
SlashCmdList.HOPHOPQUEST("free off")
stub.advance(1)
emit({ xp = xp, on = on, first = first, near = near, pick = HopHopQuest.Get("free.pick"), off = F.IsOn() })
"#);
	assert_eq!(text(&out[0]["xp"]), "xp");
	assert!(truthy(&out[0]["on"]));
	assert_eq!(text(&out[0]["first"]), "Gnoll Trouble", "the look-ahead (Tour.lua) takes the nearer quest first here");
	assert_eq!(text(&out[0]["near"]), "near");
	assert_eq!(text(&out[0]["pick"]), "balanced");
	assert!(!truthy(&out[0]["off"]));
}

#[test]
fn turning_free_mode_on_and_off_sounds_once_by_any_way_and_a_restored_tab_is_silent() {
	let script = r#"
SOUNDKIT = { IG_QUEST_LOG_OPEN = 8441, IG_QUEST_LOG_CLOSE = 8451 }
local function kits() local out = {} for i, k in ipairs(stub.sounds) do out[i] = k end stub.sounds = {} return out end
stub.sounds = {}
stub.advance(1)
local got = {}
assert(F.Start())
stub.advance(1)
got.start = kits()
assert(F.Start())
got.again = kits()
F.Stop()
stub.advance(1)
got.stop = kits()
F.Stop()
got.stopAgain = kits()
SlashCmdList.HOPHOPQUEST("free")
stub.advance(1)
got.slashOn = kits()
SlashCmdList.HOPHOPQUEST("free off")
stub.advance(1)
got.slashOff = kits()
SlashCmdList.HOPHOPQUEST("free on")
stub.advance(1)
got.slashOnWord = kits()
-- Ours keeps Turn off as the second row (the order rows follow it).
for _, it in ipairs(F.MenuItems()) do if it.text == "Turn off Free mode" then it.onClick() end end
stub.advance(1)
got.menuOff = kits()
F.Toggle()
stub.advance(1)
got.toggleOn = kits()
F.Toggle()
stub.advance(1)
got.toggleOff = kits()
emit(got)
"#;
	let out = run(script);
	let got = &out[0];
	for (k, want) in [
		("start", vec![8441]),
		("again", vec![]),
		("stop", vec![8451]),
		("stopAgain", vec![]),
		("slashOn", vec![8441]),
		("slashOff", vec![8451]),
		("slashOnWord", vec![8441]),
		("menuOff", vec![8451]),
		("toggleOn", vec![8441]),
		("toggleOff", vec![8451]),
	] {
		let have: Vec<i64> = got[k].as_array().map(|a| a.iter().map(|v| v.as_i64().unwrap()).collect()).unwrap_or_default();
		assert_eq!(have, want, "{k}");
	}
	let restored = run_with(
		r#"
SOUNDKIT = { IG_QUEST_LOG_OPEN = 8441, IG_QUEST_LOG_CLOSE = 8451 }
stub.advance(2)
local n = 0
for _, k in ipairs(stub.sounds) do if k == 8441 or k == 8451 then n = n + 1 end end
emit({ on = F.IsOn(), n = n })
"#,
		&Opts { saved: Some(r#"HopHopQuestCharDB = { tabs = { "lookup/free/log" }, activeTab = 1, guide = "lookup/free/log" }"#), ..Default::default() },
	);
	assert!(truthy(&restored[0]["on"]));
	assert_eq!(restored[0]["n"], 0, "restoring the tab at login plays nothing");
}

#[test]
fn the_settings_button_opens_the_main_page_beside_the_order_and_details() {
	// Settings > Questing > Quests > Free mode (HopHopQuest_Options/Quests/Options.lua): Open, which shows the Free mode
	// section's Main page (Free mode is turned on and off there, not by a second switch here), then the order, zone
	// hints and XP and drop rates.
	let out = run_with(
		r#"
take(7001)
HopHopQuest.Fire("SHOW_OPTIONS")
stub.advance(0.3)
local O = HopHopQuest.UI.Options
local c = O.ControlByKey("free.pick")
O.Select(c.page.key, c.tab)
stub.advance(0.2)
local rows = O.Controls(c.page.key, c.tab)
local open
for _, x in ipairs(O.AllControls()) do
	if x.kind == "button" and x.label == "Free mode" then open = x end
end
open.onClick()
stub.advance(1)
local choices = {}
-- The order's choices follow the level (its third is Best rewards first at the cap): a function.
for _, ch in ipairs(type(c.choices) == "function" and c.choices() or c.choices) do choices[#choices + 1] = ch.value end
emit({ page = c.page.key, tab = c.tab, hints = rows["free.hints"] ~= nil, details = rows["free.details"] ~= nil, button = open.button,
	section = HopHopQuest.UI.Picker.Section(), shown = HopHopQuestPicker:IsShown(), freePage = F.Page and F.Page.Current() or false, on = F.IsOn(),
	choices = choices, default = HopHopQuest.GetDefault("free.pick") })
"#,
		&Opts { files: None, ..Default::default() },
	);
	let o = &out[0];
	assert_eq!(text(&o["page"]), "questing");
	assert_eq!(text(&o["tab"]), "Quests");
	assert!(truthy(&o["hints"]) && truthy(&o["details"]));
	assert_eq!(strs(&o["choices"]), ["near", "xp"]);
	assert_eq!(text(&o["default"]), "near");
	assert_eq!(text(&o["button"]), "Open");
	assert!(truthy(&o["shown"]), "the main window opens");
	assert_eq!(text(&o["section"]), "FreeMode");
	assert_eq!(text(&o["freePage"]), "main", "on the Main page");
	assert!(!truthy(&o["on"]), "opening it turns nothing on");
}

// Balanced (HopHopQuest_FreeMode/Order.lua), from 45,50: the Field Rats 20 yd west, the Ridge Gnolls 200 yd east.
// Gnoll Trouble alone loses to the nearer Rat Problem; with Gnoll Ears and Gnoll Bounty on the same gnolls, the
// gnolls are one stop for three quests (one step) and come first. Nearest takes the rats either way.
#[test]
fn balanced_takes_a_stop_several_quests_share_before_a_nearer_lone_one() {
	let script = |quests: &str, rule: &str| {
		run(&format!(
			r#"
w.moveTo(9001, 45, 50)
HopHopQuest.Set("free.pick", "{rule}")
take({quests})
assert(F.Start())
stub.advance(1)
emit({{ first = F.Route()[1].title, why = F.Why() }})
"#
		))
	};
	let alone = script("7006, 7001", "balanced");
	let shared = script("7006, 7001, 7005, 7007", "balanced");
	let near = script("7006, 7001, 7005, 7007", "near");
	assert_eq!(text(&alone[0]["first"]), "Rat Problem");
	assert_eq!(text(&shared[0]["first"]), "Gnoll Trouble");
	assert_eq!(text(&shared[0]["why"]), "Why Gnoll Trouble first: 3 of your quests here \u{b7} most XP for the trip");
	assert_eq!(text(&near[0]["first"]), "Rat Problem");
}

// Rat Problem 20 yd west, Gnoll Trouble 200 yd east: with three of its five gnolls down, Gnoll Trouble (less left
// to do, the mobs found) comes first under Balanced; Nearest keeps the rats.
#[test]
fn balanced_takes_a_quest_already_started_first() {
	let script = |rule: &str, kills: u32| {
		run(&format!(
			r#"
w.moveTo(9001, 45, 50)
HopHopQuest.Set("free.pick", "{rule}")
take(7006, 7001)
w.progress(7001, 1, {kills})
stub.advance(1)
assert(F.Start())
stub.advance(1)
emit({{ first = titles()[1], why = F.Why() }})
"#
		))
	};
	assert_eq!(text(&script("balanced", 0)[0]["first"]), "Rat Problem");
	let started = script("balanced", 3);
	assert_eq!(text(&started[0]["first"]), "Gnoll Trouble");
	assert_eq!(text(&started[0]["why"]), "Why Gnoll Trouble first: started \u{b7} most XP for the trip");
	assert_eq!(text(&script("near", 3)[0]["first"]), "Rat Problem");
}

// Finished quests only, from 56.5,68.3: Marshal Hale (Gnoll Ears, 1,100 XP) about 50 s away, Ranger Ilse about 75 s.
// Ilse taking two of them (Snare Check and Tusk Tally, 1,900 XP) is the better stop; taking one, Hale is.
// Nearest goes to Hale.
#[test]
fn balanced_takes_the_npc_that_takes_several_finished_quests_first() {
	let script = |rule: &str, quests: &str| {
		run(&format!(
			r#"
w.moveTo(9001, 56.5, 68.3)
HopHopQuest.Set("free.pick", "{rule}")
take({quests})
w.progress(7005, 1, 6)
for _, q in ipairs({{ {quests} }}) do if q ~= 7005 then w.progress(q, 1, 1) end end
stub.advance(1)
assert(F.Start())
stub.advance(1)
emit({{ first = titles()[1], why = F.Why() }})
"#
		))
	};
	let two = script("balanced", "7005, 7008, 7009");
	assert_eq!(text(&two[0]["first"]), "Snare Check");
	assert_eq!(text(&two[0]["why"]), "Why Snare Check first: 2 hand-ins at one stop \u{b7} most XP for the trip");
	assert_eq!(text(&script("balanced", "7005, 7009")[0]["first"]), "Gnoll Ears");
	assert_eq!(text(&script("near", "7005, 7008, 7009")[0]["first"]), "Gnoll Ears");
}

// Balanced holds its first quest while the player walks: Rat Problem (80 yd west) first from the camp; 30 yd east
// Gnoll Trouble scores a little better, too little to move the arrow (the card says why); standing by the gnolls,
// they come first.
#[test]
fn balanced_holds_the_first_quest_while_the_player_walks() {
	let out = run(r#"
take(7006, 7001)
assert(F.Start())
stub.advance(1)
local first = titles()[1]
w.moveTo(9001, 51.5, 50)
F.Plan(true)
stub.advance(1)
local small, why = titles()[1], F.Why()
w.moveTo(9001, 55, 50)
F.Plan(true)
stub.advance(1)
emit({ first = first, small = small, why = why, there = titles()[1] })
"#);
	assert_eq!(text(&out[0]["first"]), "Rat Problem");
	assert_eq!(text(&out[0]["small"]), "Rat Problem");
	assert_eq!(text(&out[0]["why"]), "Why Rat Problem first: kept while you walk");
	assert_eq!(text(&out[0]["there"]), "Gnoll Trouble");
}

#[test]
fn recalibrate_plans_the_order_again_from_where_the_player_stands() {
	let out = run(r#"
take(7001, 7002, 7003)
assert(F.Start())
stub.advance(1)
emit({ live = live() })
-- Walked to the Boar Hunt's hills in the same zone: nothing the plan reads moved, so it stays as it was.
w.moveTo(9001, 31, 50)
stub.advance(1)
emit({ live = live() })
HopHopQuest.Engine.Recalibrate()
stub.advance(1)
emit({ live = live(), titles = titles() })
"#);
	assert_eq!(text(&out[0]["live"]), "Gnoll Trouble");
	assert_eq!(text(&out[1]["live"]), "Gnoll Trouble");
	assert_eq!(text(&out[2]["live"]), "Boar Hunt", "{out:?}");
}

// Most XP a minute looks ahead (HopHopQuest_FreeMode/Tour.lua). Three quests on the free-mode map, the player at the
// camp (50,50): Eastern Order's gnolls 100 yd east, handed in 900 yd further east (95,50); two Western Orders
// at the far west (10,50 and 12,50), handed in beside them (10,52). The rate alone takes the eastern one first,
// then walks 1,700 yd back; taking the western pair first and the eastern one last walks about 400 yd less.
thread_local! {
	static TOUR_PACK: CodexPack = {
		let mut codex = fixture("free-mode.json");
		let npc = |id: u32, name: &str, x: u32, y: u32| {
			json!({"id": id, "name": name, "level": 30, "levelMax": 30, "faction": null, "rare": false, "elite": false, "boss": false,
				"instance": null, "roles": [], "spawns": [{"map": 9001, "x": x, "y": y, "f": "e"}]})
		};
		let quest = |id: u32, title: &str, mob: u32, end: u32, xp: u32| {
			json!({"id": id, "title": title, "level": 20, "minLevel": 15, "faction": "A", "races": null, "classes": null,
				"start": {"npc": [5001], "object": [], "item": []}, "end": {"npc": [end], "object": []},
				"objectives": [{"type": "kill", "id": mob, "count": 3, "text": format!("Order Mob {mob}")}],
				"pre": [], "preAny": [], "zone": 9001, "rewards": [], "choices": [], "xp": xp})
		};
		for n in [npc(5201, "Eastern Mob", 55, 50), npc(5202, "Western Mob", 10, 50), npc(5203, "Western Mob Two", 12, 50), npc(5210, "Far Easterner", 95, 50), npc(5211, "Western Steward", 10, 52)] {
			let id = n["id"].to_string();
			codex["npcs"][id] = n;
		}
		for q in [quest(7201, "Eastern Order", 5201, 5210, 1000), quest(7202, "Western Order", 5202, 5211, 900), quest(7203, "Western Order Two", 5203, 5211, 900)] {
			let id = q["id"].to_string();
			codex["quests"][id] = q;
		}
		write_codex_pack(&codex, &CodexOpts::default())
	};
}

const TOUR_HELPERS: &str = r#"
local TITLE = { [7201] = "Eastern Order", [7202] = "Western Order", [7203] = "Western Order Two" }
local function takeOrders()
	for q, title in pairs(TITLE) do w.accept(q, { { text = "Order Mob " .. (q + 5201 - 7201) .. " slain: 0/3", required = 3 } }, title) end
	stub.advance(1)
end
"#;

#[test]
fn most_xp_a_minute_looks_ahead_so_the_far_pair_comes_before_the_quest_that_strands_you() {
	let pack = TOUR_PACK.with(|p| p.stub_lua.clone());
	let out = run_pack(
		&pack,
		&format!(
			r#"{TOUR_HELPERS}
takeOrders()
HopHopQuest.Set("free.pick", "xp")
assert(F.Start())
stub.advance(1)
emit({{ titles = titles(), live = live() }})
HopHopQuest.Set("free.pick", "near")
stub.advance(1)
emit({{ titles = titles(), live = live() }})
"#
		),
		&Opts::default(),
	);
	// Most XP: the western pair first (one stop, named for its place, as upstream 0.4.5 joins quests that share a
	// stop), the eastern order last; Eastern Order has the best rate alone.
	assert_eq!(strs(&out[0]["titles"]), ["Hale's Reach", "Eastern Order"]);
	assert_eq!(text(&out[0]["live"]), "Hale's Reach");
	// Nearest first is as it was: the nearest quest first.
	assert_eq!(strs(&out[1]["titles"])[0], "Eastern Order");
}

#[test]
fn the_look_ahead_keeps_the_last_first_quest_when_another_saves_only_a_few_seconds() {
	let pack = TOUR_PACK.with(|p| p.stub_lua.clone());
	let out = run_pack(
		&pack,
		&format!(
			r#"{TOUR_HELPERS}
takeOrders()
HopHopQuest.Set("free.pick", "xp")
assert(F.Start())
stub.advance(1)
local first = live()
-- The two western orders are 40 yd apart: standing by the one that is not first, its rate wins, but its log plays out
-- no more than a few seconds sooner, so the quest that was first stays.
local other = first == "Western Order" and "Western Order Two" or "Western Order"
w.moveTo(9001, other == "Western Order" and 10 or 12, 50)
F.Plan(true)
stub.advance(1)
emit({{ first = first, after = live() }})
"#
		),
		&Opts::default(),
	);
	assert_eq!(text(&out[0]["after"]), text(&out[0]["first"]));
}

// Balanced's cost for leaving quests behind (Order.BALANCED `leave`) is for a quest the trip really leaves. From
// 41.2,42.7 Marshal Hale (Lurkers in the Marsh, finished) is 46 s away and the Field Rats (Rat Problem, open) 31 s, 14 s
// short of Hale on the same walk: the rats are beside the stop, so the hand-in costs nothing more and stays first.
// Counted as left (`beside` below zero, as it was), the hand-in cost four times its walk on this stretch only, and the
// arrow went hand-in, rats, hand-in within 12 s (scenario_free seeds 71, 124, 629, 633, 636).
// The Hill Boars 400 yd west of Hale are not beside him: from 33,47 the hand-in still pays for leaving Boar Hunt.
#[test]
fn balanced_charges_no_leaving_for_a_quest_right_beside_the_stop() {
	let script = |at: &str, other: u32, set: &str| {
		run_whole(&format!(
			r#"
w.moveTo(9001, {at})
HopHopQuest.Set("free.pick", "balanced")
take(7003, {other})
w.finish(7003)
stub.advance(1)
assert(F.Start())
stub.advance(1)
{set}
F.Plan(true)
stub.advance(1)
local rows, leave = F.Route(), {{}}
for _, r in ipairs(rows) do leave[r.title] = r.bal.leave end
emit({{ first = rows[1].title, leave = leave }})
"#
		))
	};
	let was = script("41.2, 42.7", 7006, "HopHopQuest.FreeOrder.BALANCED.beside = -1");
	assert_eq!(text(&was[0]["first"]), "Rat Problem", "the case: counted as left, the hand-in waited");
	assert!(was[0]["leave"]["Lurkers in the Marsh"].as_f64().unwrap() > 0.0, "{was:?}");
	let now = script("41.2, 42.7", 7006, "");
	assert_eq!(text(&now[0]["first"]), "Lurkers in the Marsh", "{now:?}");
	assert_eq!(now[0]["leave"]["Lurkers in the Marsh"].as_f64(), Some(0.0), "{now:?}");
	let left = script("33, 47", 7002, "");
	assert!(left[0]["leave"]["Lurkers in the Marsh"].as_f64().unwrap() > 0.0, "a quest 400 yd from the stop is left: {left:?}");
}

// The turn rule (HopHopQuest_FreeMode/Turn.lua): on one walk the arrow does not go back to a quest it turned away
// from. The walk of the test above, with the old cost back so the score steps twice: at 38.3,39.6 the hand-in is
// first; 85 yd on the rats come within 45 s and take the arrow; 84 yd on the hand-in is within 45 s too and scores
// 60% higher. The rule keeps the rats first; without it the arrow went back to the hand-in.
const TURN_WALK: &str = r#"
w.moveTo(9001, 38.3, 39.6)
HopHopQuest.Set("free.pick", "balanced")
take(7003, 7006)
w.finish(7003)
stub.advance(1)
assert(F.Start())
stub.advance(1)
HopHopQuest.FreeOrder.BALANCED.beside = -1
local function barred()
	local out = {}
	for q in pairs(HopHopQuest.FreeTurn.Barred() or {}) do out[#out + 1] = q end
	return out
end
local seen = { F.Route()[1].title }
local function walk(x, y)
	w.moveTo(9001, x, y)
	stub.advance(3)
	seen[#seen + 1] = F.Route()[1].title
end
"#;

#[test]
fn the_arrow_does_not_go_back_to_a_quest_it_turned_away_from_on_one_walk() {
	let script = |set: &str| run_whole(&format!("{TURN_WALK}{set}\nwalk(41.2, 42.7)\nwalk(43.5, 46.2)\nemit({{ seen = seen, barred = barred(), why = F.Why() }})"));
	let was = script("HopHopQuest.FreeTurn.Barred = function() end");
	assert_eq!(strs(&was[0]["seen"]), ["Lurkers in the Marsh", "Rat Problem", "Lurkers in the Marsh"], "the case: A, B, A on one walk");
	let now = script("");
	assert_eq!(strs(&now[0]["seen"]), ["Lurkers in the Marsh", "Rat Problem", "Rat Problem"]);
	assert_eq!(now[0]["barred"], json!([7003]));
	// The why line gives a reason that holds for the quest kept: it is the nearer one (alone, "kept while you walk").
	assert_eq!(text(&now[0]["why"]), "Why Rat Problem first: nearest");
}

// What ends a turn's hold: the player walks away from the quest the arrow leads to (Course.Reach.DEVIATE yards past
// the nearest they came), the quest log changes, or the player plans by hand (a pin, Recalibrate, a setting).
#[test]
fn a_turn_is_held_until_the_player_walks_away_the_log_changes_or_the_player_chooses() {
	let script =
		|then: &str| run_whole(&format!("{TURN_WALK}walk(41.2, 42.7)\nwalk(43.5, 46.2)\nlocal held = #barred()\n{then}\nemit({{ held = held, after = #barred(), first = F.Route()[1].title }})"));
	// 91 yd from the rats at the nearest; back at 38,40 the player is 256 yd from them.
	let away = script("walk(40.7, 43)\nwalk(38, 40)");
	assert_eq!((away[0]["held"].as_u64(), away[0]["after"].as_u64()), (Some(1), Some(0)), "{away:?}");
	// On toward the rats nothing ends it.
	let on = script("walk(44.7, 48.1)");
	assert_eq!((on[0]["after"].as_u64(), text(&on[0]["first"])), (Some(1), "Rat Problem"), "{on:?}");
	let log = script("w.progress(7006, 1, 5)\nstub.advance(1)");
	assert_eq!(log[0]["after"].as_u64(), Some(0), "{log:?}");
	let chosen = script("F.Plan(true)\nstub.advance(1)");
	assert_eq!((chosen[0]["after"].as_u64(), text(&chosen[0]["first"])), (Some(0), "Lurkers in the Marsh"), "{chosen:?}");
}

// A barred quest is no first quest for the pick (Order.Sort) nor for the look-ahead (Tour.Order). The orders of
// the look-ahead test above: the rate alone puts Eastern Order first, the look-ahead the western pair.
#[test]
fn a_barred_quest_comes_first_in_neither_the_pick_nor_the_look_ahead() {
	let pack = TOUR_PACK.with(|p| p.stub_lua.clone());
	let out = run_pack(
		&pack,
		&format!(
			r#"{TOUR_HELPERS}
takeOrders()
HopHopQuest.Set("free.pick", "xp")
assert(F.Start())
stub.advance(1)
local Order, Tour, direct, from = HopHopQuest.FreeOrder, HopHopQuest.FreeTour, HopHopQuest.DirectTravelCost, HopHopQuest.PlayerPoint()
local function rows() local out = {{}} for i, r in ipairs(F.Route()) do out[i] = r end return out end
local rate = Order.Sort(rows(), "xp", nil, nil, direct)[1].title
local rateBarred = Order.Sort(rows(), "xp", nil, nil, direct, {{ [7201] = true }})[1].title
local ahead = Tour.Sort(Order.Sort(rows(), "xp", nil, nil, direct), from)[1].title
local aheadBarred = Tour.Sort(Order.Sort(rows(), "xp", nil, nil, direct), from, nil, nil, {{ [7202] = true, [7203] = true }})[1].title
emit({{ rate = rate, rateBarred = rateBarred, ahead = ahead, aheadBarred = aheadBarred }})
"#
		),
		&Opts::default(),
	);
	assert_eq!(text(&out[0]["rate"]), "Eastern Order");
	assert_ne!(text(&out[0]["rateBarred"]), "Eastern Order");
	assert_ne!(text(&out[0]["ahead"]), "Eastern Order");
	assert_eq!(text(&out[0]["aheadBarred"]), "Eastern Order");
}

#[test]
fn banked_quest_item_guides_to_bank_before_turnin_6483() {
	let out = run(r#"
local inBags, inBank = 0, 1
local origCount = HopHopQuest.Compat.GetItemCount
HopHopQuest.Compat.GetItemCount = function(id, includeBank)
	if id == 8003 then return includeBank and (inBags + inBank) or inBags end
	return origCount(id, includeBank)
end
HopHopQuest.Materials = HopHopQuest.Materials or {}
HopHopQuest.Materials.Nearest = function(kind)
	if kind == "bank" then return { id = 9901, name = "Banker Todd", map = 9001, x = 40, y = 40 } end
end
take(7006)
w.progress(7006, 1, 5)
stub.advance(1)
assert(F.Start())
stub.advance(1)
local stepsBank = F.Steps()
local g1 = stepsBank[1].goals[1]
-- Withdraw the item from the bank into bags: now the turn-in leads directly.
inBags, inBank = 1, 0
stub.fire("BAG_UPDATE_DELAYED")
stub.advance(1)
local stepsBags = F.Steps()
emit({
	bankGoal = g1.t,
	bankItem = g1.item,
	bankNote = g1.note,
	bankNpc = g1.npcName,
	bagsGoal = stepsBags[1].goals[#stepsBags[1].goals].t,
	bagsHasBankGoal = stepsBags[1].goals[1].note == "In your bank",
})
"#);
	assert_eq!(text(&out[0]["bankGoal"]), "collect");
	assert_eq!(out[0]["bankItem"], 8003);
	assert_eq!(text(&out[0]["bankNote"]), "In your bank");
	assert_eq!(text(&out[0]["bankNpc"]), "Banker Todd");
	assert_eq!(text(&out[0]["bagsGoal"]), "turnin");
	assert_eq!(out[0]["bagsHasBankGoal"], false);
}
