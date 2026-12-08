//! The quest helper heads-up (addon/HopHopQuest/UI/AutomationClash.lua over Core/OtherAutomation.lua, fork switch
//! fork.automationClash): one card, once for each addon, when Leatrix Plus has Automate quests on while HopHopQuest's own
//! auto-accept or auto-turn-in is on. Over the real UI modules with the fake Engine of stub_ui.lua.

use forge_addontest::{emitted, Addon, RunAddon};
use serde_json::{json, Value};

const FILES: [&str; 3] = ["Core/Core.xml", "Theme/Theme.xml", "UI/UI.xml"];

const SETUP: &str = r#"local CT, AC = HopHopQuest.UI.ClassToast, HopHopQuest.UI.AutomationClash
CT.Check = function() return false end -- the class quest card stays out of these
local opened = {}
SlashCmdList = SlashCmdList or {}
SlashCmdList.Leatrix_Plus = function(arg) opened[#opened + 1] = arg end
local function leatrix(on)
	stub.addonsLoaded.Leatrix_Plus = true
	LeaPlusDB = { AutomateQuests = on and "On" or "Off" }
end
local function card()
	local f = CT.frame
	if not (f and f:IsShown()) then return { shown = false } end
	return { shown = true, kind = CT.current and CT.current.kind, title = f.Title:GetText(),
		act = f.Act:IsShown() and f.Act.Label:GetText() or false, more = f.More:IsShown() and f.More.Label:GetText() or false,
		off = f.Off:IsShown() and f.Off.Label:GetText() or false, later = f.Later:IsShown() and f.Later.Label:GetText() or false }
end
local function login() stub.advance(AC.DELAY + 2) end
local function mine() return HopHopQuest.DB().automationClash or {} end
"#;

fn run(script: &str) -> Vec<Value> {
	emitted(&RunAddon {
		stubs: vec!["stub_ui.lua"],
		before: String::new(),
		addons: vec![Addon::files("HopHopQuest", &FILES)],
		script: format!("uistub.install()\nstub.login()\n{SETUP}\n{script}"),
		..Default::default()
	})
}

#[test]
fn leatrix_automate_quests_with_hophopquests_own_automation_shows_the_card_once() {
	let out = run(r#"
		leatrix(true)
		stub.fire("PLAYER_ENTERING_WORLD")
		login()
		local first = card()
		CT.frame.Later:Click()
		local again = AC.Check()
		emit({ first = first, again = again, shown = card().shown, answer = mine().leatrix })"#);
	assert_eq!(
		out[0],
		json!({
			"first": {
				"shown": true,
				"kind": "automationclash",
				"title": "Leatrix Plus also takes quests for you",
				"act": "Open Leatrix Plus",
				"more": "Turn off HopHopQuest's",
				"off": "Keep both, stop asking",
				"later": "Close",
			},
			"again": false,
			"shown": false,
			"answer": "seen",
		})
	);
}

#[test]
fn no_card_without_a_clash() {
	let out = run(r#"
		-- Leatrix off, then Leatrix on with HopHopQuest's own automation off, then Leatrix not installed.
		leatrix(false)
		local off = AC.Due() ~= nil
		leatrix(true)
		HopHopQuest.Set("behavior.autoAccept", false)
		HopHopQuest.Set("behavior.autoTurnin", false)
		local mineOff = AC.Due() ~= nil
		HopHopQuest.Set("behavior.autoAccept", true)
		stub.addonsLoaded.Leatrix_Plus = nil
		local absent = AC.Due() ~= nil
		LeaPlusDB = nil
		stub.addonsLoaded.Leatrix_Plus = true
		local noData = AC.Due() ~= nil
		emit({ off = off, mineOff = mineOff, absent = absent, noData = noData })"#);
	assert_eq!(out[0], json!({ "off": false, "mineOff": false, "absent": false, "noData": false }));
}

#[test]
fn either_of_hophopquests_two_automations_is_enough_for_the_card() {
	let out = run(r#"
		leatrix(true)
		HopHopQuest.Set("behavior.autoAccept", false)
		local turnin = AC.Due() ~= nil
		HopHopQuest.Set("behavior.autoAccept", true)
		HopHopQuest.Set("behavior.autoTurnin", false)
		emit({ turnin = turnin, accept = AC.Due() ~= nil })"#);
	assert_eq!(out[0], json!({ "turnin": true, "accept": true }));
}

#[test]
fn open_leatrix_plus_runs_its_slash_command_and_the_card_stays_away_after() {
	let out = run(r#"
		leatrix(true)
		AC.Check()
		CT.frame.Act:Click()
		emit({ opened = opened, answer = mine().leatrix, due = AC.Due() ~= nil })"#);
	assert_eq!(out[0], json!({ "opened": [""], "answer": "opened", "due": false }));
}

#[test]
fn open_says_so_when_the_other_addon_has_no_command() {
	let out = run(r#"
		leatrix(true)
		SlashCmdList.Leatrix_Plus = nil
		local lines = {}
		local print = HopHopQuest.Print
		HopHopQuest.Print = function(text) lines[#lines + 1] = text end
		AC.Check()
		CT.frame.Act:Click()
		HopHopQuest.Print = print
		emit({ lines = lines })"#);
	assert_eq!(out[0], json!({ "lines": ["Leatrix Plus did not open. Open it yourself and untick Automate quests."] }));
}

#[test]
fn turn_off_hophopquests_switches_both_automations_off_and_leaves_the_other_addon_alone() {
	let out = run(r#"
		leatrix(true)
		AC.Check()
		CT.frame.More:Click()
		emit({ accept = HopHopQuest.Get("behavior.autoAccept"), turnin = HopHopQuest.Get("behavior.autoTurnin"),
			answer = mine().leatrix, theirs = LeaPlusDB.AutomateQuests, due = AC.Due() ~= nil })"#);
	assert_eq!(out[0], json!({ "accept": false, "turnin": false, "answer": "off", "theirs": "On", "due": false }));
}

#[test]
fn keep_both_stops_the_card_and_hophopquests_automation_stays_on() {
	let out = run(r#"
		leatrix(true)
		AC.Check()
		CT.frame.Off:Click()
		emit({ accept = HopHopQuest.Get("behavior.autoAccept"), answer = mine().leatrix, due = AC.Due() ~= nil })"#);
	assert_eq!(out[0], json!({ "accept": true, "answer": "keep", "due": false }));
}

#[test]
fn the_switch_off_keeps_the_card_away() {
	let out = run(r#"
		leatrix(true)
		HopHopQuest.Set("fork.automationClash", false)
		stub.fire("PLAYER_ENTERING_WORLD")
		login()
		emit({ shown = card().shown, due = AC.Due() ~= nil })"#);
	assert_eq!(out[0], json!({ "shown": false, "due": false }));
}

#[test]
fn the_card_waits_while_another_card_is_up_and_shows_when_it_is_free() {
	let out = run(r#"
		leatrix(true)
		CT.ShowCard({ kind = "other", title = "Other card", head = "X", facts = "X", icon = HopHopQuest.Theme.Media("icon-collect"), iconColor = "accent", act = { label = "Go", run = function() end } })
		AC.Check()
		local waiting = card().kind
		CT.Hide()
		stub.advance(HopHopQuest.Busy.RETRY + 1)
		emit({ waiting = waiting, after = card().kind })"#);
	assert_eq!(out[0], json!({ "waiting": "other", "after": "automationclash" }));
}

#[test]
fn the_command_shows_the_card_again_and_says_so_when_nothing_clashes() {
	let out = run(r#"
		local lines = {}
		local print = HopHopQuest.Print
		HopHopQuest.Print = function(text) lines[#lines + 1] = text end
		HopHopQuest.RunCommand("automation")
		leatrix(true)
		AC.Check()
		CT.frame.Later:Click()
		HopHopQuest.RunCommand("automation")
		HopHopQuest.Print = print
		emit({ lines = lines, shown = card().kind })"#);
	assert_eq!(out[0], json!({ "lines": ["No other addon takes quests for you."], "shown": "automationclash" }));
}
