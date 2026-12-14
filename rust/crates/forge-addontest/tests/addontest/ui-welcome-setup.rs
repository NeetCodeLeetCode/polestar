//! The setup page of Install (addon/HopHopQuest/UI/WelcomeSetup.lua, fork switch fork.setupPage): "How do you want to
//! level?", with Autopilot, Free mode and Custom. Page 2 of a new account's Install, with Autopilot set when the page
//! first shows; Free mode puts the old settings back, keeps quests accepted and handed in, and starts Free mode when
//! Install closes; Custom changes nothing and adds a page of the main switches, Autopilot first. Install is one
//! flow: no window shows the page on its own for an account that had its Install, and one that opens again shows it
//! in the same place with the mode in use marked. The Autopilot mode also turns on the quiet helpers (kill counts on nameplates, drop chances on
//! tooltips) that still have their defaults; Free mode after it puts them back, and an account that picked a mode
//! before the helpers came keeps its settings.

use forge_addontest::{emitted, Addon, RunAddon};
use serde_json::{json, Value};

fn truthy(v: &Value) -> bool {
	!matches!(v, Value::Null | Value::Bool(false))
}

// Quests/QuestDB.lua registers the quiet helpers' settings (qol.questDropChance; qol.nameplateIcons is on by default now).
const FILES: [&str; 4] = ["Core/Core.xml", "Theme/Theme.xml", "Quests/QuestDB.lua", "UI/UI.xml"];

const ACCOUNT_SEEN: &str = "HopHopQuestDB = { schema = 1, settings = {}, welcomeSeen = 1 }";
const CHAR_SEEN: &str = "HopHopQuestCharDB = { schema = 1, welcomeSeen = 1 }";

const HEAD: &str = r#"local savedSeen = HopHopQuestDB and HopHopQuestDB.welcomeSeen
local savedChar = HopHopQuestCharDB and HopHopQuestCharDB.welcomeSeen
uistub.install()
HopHopQuest.DB().welcomeSeen = savedSeen
HopHopQuest.CharState().welcomeSeen = savedChar"#;

const TAIL: &str = r#"stub.login()
local Wel = HopHopQuest.UI.Welcome
FX = HopHopQuest.FastestXP
function shown() return HopHopQuestWelcome ~= nil and HopHopQuestWelcome:IsShown() end
function key() return (Wel.Page()) end
function step() local _, at, n = Wel.Page(); return at .. " of " .. n end
-- The option cards of the group titled `title`: the names shown and the one picked.
function setup()
	for _, g in ipairs(HopHopQuestWelcome.Groups) do
		if g.Title:GetText() == "Your mode" then return g end
	end
end
function picked()
	for _, c in ipairs(setup().cards) do
		if c:IsShown() and c.psSelected then return c.Name:GetText() end
	end
	return false
end
function card(name)
	for _, c in ipairs(setup().cards) do if c:IsShown() and c.Name:GetText() == name then return c end end
end"#;

fn run_with(script: &str, saved: Option<&str>, before: &str) -> Value {
	emitted(&RunAddon {
		stubs: vec!["stub_ui.lua"],
		addons: vec![Addon::files("HopHopQuest", &FILES)],
		saved: saved.map(|s| ("HopHopQuest".to_string(), s.to_string())).into_iter().collect(),
		script: format!("{HEAD}\n{before}\n{TAIL}\n{script}"),
		..Default::default()
	})
	.remove(0)
}

fn seen_account(script: &str, before: &str) -> Value {
	run_with(script, Some(&format!("{ACCOUNT_SEEN}\n{CHAR_SEEN}")), before)
}

#[test]
fn a_new_account_gets_the_page_second_with_autopilot_set_when_it_shows() {
	let out = run_with(
		r#"
		stub.advance(3)
		local first = { key = key(), on = FX.On() }
		HopHopQuestWelcome.Next:Click()
		local names = {}
		for _, c in ipairs(setup().cards) do if c:IsShown() then names[#names + 1] = c.Name:GetText() end end
		local second = { key = key(), step = step(), on = FX.On(), state = FX.State(), picked = picked() }
		local hero = HopHopQuestWelcome.pages.setup.Hero.Title:GetText()
		HopHopQuestWelcome.Next:Click()
		emit({ first = first, second = second, hero = hero, names = names, third = key() })"#,
		None,
		"",
	);
	assert_eq!(out["first"], json!({ "key": "welcome", "on": false }), "nothing is set before the page shows");
	assert_eq!(out["second"], json!({ "key": "setup", "step": "2 of 6", "on": true, "state": "on", "picked": "Autopilot (recommended)" }));
	assert_eq!(out["hero"], "How do you want to level?");
	assert_eq!(out["names"], json!(["Autopilot (recommended)", "Free mode", "Custom"]));
	assert_eq!(out["third"], "questing", "Custom is not picked, so its page is not in the list");
}

#[test]
fn custom_changes_nothing_and_adds_a_page_whose_rows_write_the_real_settings_autopilot_first() {
	let out = run_with(
		r#"
		stub.advance(3)
		HopHopQuestWelcome.Next:Click()
		card("Custom"):Click()
		local after = { picked = picked(), step = step(), on = FX.On(), state = FX.State() }
		HopHopQuestWelcome.Next:Click()
		local rows = HopHopQuest.UI.WelcomeSetup.Rows()
		local page = key()
		local before = { grey = HopHopQuest.Get("behavior.skipGrey"), slow = HopHopQuest.Get("behavior.skipSlow") }
		rows[3]:Click() -- Skip grey and slow quests
		local row = { grey = HopHopQuest.Get("behavior.skipGrey"), slow = HopHopQuest.Get("behavior.skipSlow"), state = FX.State() }
		rows[1]:Click() -- Autopilot
		local auto = { on = FX.On(), slow = HopHopQuest.Get("behavior.skipSlow") }
		HopHopQuestWelcome.Back:Click()
		emit({ after = after, page = page, count = #rows, before = before, row = row, auto = auto, picked = picked() })"#,
		None,
		"",
	);
	assert_eq!(out["after"], json!({ "picked": "Custom", "step": "2 of 7", "on": true, "state": "on" }), "nothing changes");
	assert_eq!(out["page"], "setup-rows");
	assert_eq!(out["count"], 8);
	assert_eq!(out["before"], json!({ "grey": true, "slow": true }), "Autopilot wrote them");
	assert_eq!(out["row"], json!({ "grey": false, "slow": false, "state": "customized" }), "one row, two settings");
	assert_eq!(out["auto"], json!({ "on": false, "slow": false }), "the Autopilot row is the real switch");
	assert_eq!(out["picked"], "Custom", "a changed row keeps Custom in use");
}

#[test]
fn free_mode_turns_autopilot_off_keeps_quest_automation_and_starts_free_mode_when_install_closes() {
	let out = run_with(
		r#"
		local starts = 0
		HopHopQuest.Free = { IsOn = function() return false end, Start = function() starts = starts + 1 end }
		stub.advance(3)
		HopHopQuestWelcome.Next:Click()
		local on = { on = FX.On(), slow = HopHopQuest.Get("behavior.skipSlow") }
		HopHopQuest.Set("behavior.autoAccept", false)
		card("Free mode"):Click()
		local free = { on = FX.On(), slow = HopHopQuest.Get("behavior.skipSlow"), accept = HopHopQuest.Get("behavior.autoAccept"),
			turnin = HopHopQuest.Get("behavior.autoTurnin"), picked = picked(), step = step() }
		stub.advance(2)
		local open = starts
		HopHopQuestWelcome:Hide()
		stub.advance(2)
		emit({ on = on, free = free, open = open, closed = starts })"#,
		None,
		"",
	);
	assert_eq!(out["on"], json!({ "on": true, "slow": true }));
	assert_eq!(
		out["free"],
		json!({ "on": false, "slow": false, "accept": true, "turnin": true, "picked": "Free mode", "step": "2 of 6" }),
		"the old settings come back, with quests accepted and handed in"
	);
	assert_eq!(out["open"], 0, "not under the window");
	assert_eq!(out["closed"], 1, "once Install closes");
}

#[test]
fn free_mode_does_not_start_when_another_mode_was_picked_after_it() {
	let out = run_with(
		r#"
		local starts = 0
		HopHopQuest.Free = { IsOn = function() return false end, Start = function() starts = starts + 1 end }
		stub.advance(3)
		HopHopQuestWelcome.Next:Click()
		card("Free mode"):Click()
		card("Autopilot (recommended)"):Click()
		HopHopQuestWelcome:Hide()
		stub.advance(2)
		emit({ starts = starts, on = FX.On(), picked = HopHopQuest.UI.WelcomeSetup.Choice() })"#,
		None,
		"",
	);
	assert_eq!(out, json!({ "starts": 0, "on": true, "picked": "autopilot" }));
}

#[test]
fn an_account_that_had_its_install_is_never_shown_the_page_on_its_own() {
	let out = seen_account(
		r#"
		stub.advance(200)
		emit({ shown = shown(), pending = HopHopQuest.UI.Welcome.Busy(), alone = HopHopQuest.UI.Welcome.ShowOnly, due = HopHopQuest.UI.WelcomeSetup.Due, look = HopHopQuest.UI.WelcomeSetup.Look })"#,
		"",
	);
	assert_eq!(out["shown"], false, "no window opens for an account that had its Install: {out}");
	assert_eq!(out["pending"], false);
	assert_eq!(json!([out["alone"], out["due"], out["look"]]), json!([null, null, null]), "the page-alone path is gone: {out}");
}

#[test]
fn install_opened_again_shows_the_page_in_its_place_with_the_mode_in_use_marked_and_nothing_changed() {
	let out = seen_account(
		r#"
		HopHopQuest.Set("behavior.fastestXp", true)
		HopHopQuest.UI.Welcome.Show()
		local first = key()
		HopHopQuestWelcome.Next:Click()
		local up = { key = key(), picked = picked(), step = step() }
		card("Custom"):Click()
		emit({ first = first, up = up, custom = { picked = picked(), step = step() } })"#,
		"",
	);
	assert_eq!(out["first"], "welcome");
	assert_eq!(out["up"]["key"], "setup");
	assert_eq!(out["up"]["picked"], "Autopilot (recommended)", "{out}");
	assert!(out["up"]["step"].as_str().unwrap().starts_with("2 of "), "{out}");
	assert_eq!(out["custom"]["picked"], "Custom");
}

#[test]
fn the_page_is_missing_with_its_switch_off_and_the_footer_keeps_its_places_on_every_page() {
	let out = run_with(
		r#"
		HopHopQuest.Set("fork.setupPage", false)
		stub.advance(3)
		local seen = {}
		local at = 0
		while true do
			seen[#seen + 1] = key()
			local W = HopHopQuestWelcome
			-- Back sits left of the main button on every page but the first; Skip is gone from the last page.
			local _, rel = W.Back:GetPoint(1)
			local main = W.Next:IsShown() and W.Next or (W.Start:IsShown() and W.Start or W.Finish)
			seen[#seen] = seen[#seen] .. ":" .. tostring(not W.Back:IsShown() or rel == main) .. ":" .. tostring(W.Skip:IsShown())
			if W.Finish:IsShown() then break end
			W.Next:Click()
			at = at + 1
			if at > 20 then break end
		end
		emit(seen)"#,
		None,
		"",
	);
	let list: Vec<&str> = out.as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
	assert!(list.iter().all(|k| !k.starts_with("setup")), "no setup page with its switch off: {out}");
	assert!(list.iter().all(|k| k.contains(":true:")), "Back stays left of the main button, and Skip hides only on the last page: {out}");
	assert!(list.last().unwrap().ends_with(":false"), "Skip is gone from the last page: {out}");
	assert!(list[..list.len() - 1].iter().all(|k| k.ends_with(":true")), "{out}");
}

// The quiet helpers' settings, as one table to compare.
const HELPERS: &str = r#"function helpers()
	return { drops = HopHopQuest.Get("qol.questDropChance") }
end"#;

#[test]
fn the_autopilot_mode_turns_the_quiet_helpers_on_and_free_mode_puts_them_back() {
	let out = run_with(
		&format!(
			r#"{HELPERS}
		stub.advance(3)
		local before = helpers()
		HopHopQuestWelcome.Next:Click()
		local shown = helpers()
		card("Free mode"):Click()
		local free = helpers()
		card("Custom"):Click()
		local custom = helpers()
		card("Autopilot (recommended)"):Click()
		local again = helpers()
		card("Custom"):Click()
		emit({{ before = before, shown = shown, free = free, custom = custom, again = again, kept = helpers() }})"#
		),
		None,
		"",
	);
	assert_eq!(out["before"], json!({ "drops": false }), "off until the page shows");
	assert_eq!(out["shown"], json!({ "drops": true }), "Autopilot is set when the page shows, with its helpers");
	assert_eq!(out["free"], json!({ "drops": false }), "Free mode puts them back");
	assert_eq!(out["custom"], json!({ "drops": false }), "Custom changes nothing");
	assert_eq!(out["again"], json!({ "drops": true }), "a new pick of Autopilot turns them on again");
	assert_eq!(out["kept"], json!({ "drops": true }), "Custom keeps what Autopilot set");
}

#[test]
fn a_helper_the_player_set_stays_as_it_is() {
	let out = run_with(
		&format!(
			r#"{HELPERS}
		HopHopQuest.Set("qol.questDropChance", true)
		stub.advance(3)
		HopHopQuestWelcome.Next:Click()
		local auto = helpers()
		card("Free mode"):Click()
		emit({{ auto = auto, free = helpers() }})"#
		),
		None,
		"",
	);
	assert_eq!(out["auto"], json!({ "drops": true }));
	assert_eq!(out["free"], json!({ "drops": true }), "Free mode puts back only what Autopilot turned on");
}

#[test]
fn an_account_that_picked_a_mode_before_the_helpers_keeps_its_settings() {
	for choice in ["autopilot", "custom", "free"] {
		let out = run_with(
			&format!(
				r#"{HELPERS}
		HopHopQuest.Set("behavior.fastestXp", true)
		HopHopQuest.UI.Welcome.Show("setup")
		local up = {{ shown = shown(), picked = picked() }}
		card("Autopilot (recommended)"):Click()
		emit({{ up = up, after = helpers(), on = FX.On(), mark = HopHopQuestDB.setupHelpers }})"#
			),
			Some(&format!("HopHopQuestDB = {{ schema = 1, settings = {{}}, welcomeSeen = 1, setupChoice = \"{choice}\" }}\n{CHAR_SEEN}")),
			"",
		);
		assert_eq!(out["after"], json!({ "drops": false }), "{choice}: the settings stay: {out}");
		assert_eq!(out["on"], true, "{choice}: {out}");
		assert_eq!(out["mark"], "kept", "{choice}: {out}");
	}
}

// The footer's left button in the first Install of a new account, "Skip install and use best settings": the Autopilot pick
// through the Best settings button's own function (FX.Best), the other pages skipped, and the guide for the character
// opened. Install opened again keeps the plain "Skip install" that changes nothing.
const BEST: &str = r#"function skip() return HopHopQuestWelcome.Skip end
function opened()
	for _, c in ipairs(uistub.calls) do if c[1] == "OpenTab" or c[1] == "SetGuide" then return c[2] end end
end"#;

#[test]
fn the_first_installs_skip_sets_the_best_mix_closes_install_and_opens_the_guide() {
	let out = run_with(
		&format!(
			r#"{BEST}
		HopHopQuest.Set("behavior.groupQuests", "skip")
		stub.advance(3)
		local label = skip().Label:GetText()
		local tip = skip().psTipLines[1]
		skip():Click()
		local mix = {{}}
		for _, lv in ipairs(FX.LEVERS) do mix[lv.key] = HopHopQuest.Get(lv.key) end
		emit({{ label = label, tip = tip, closed = not shown(), on = FX.On(), state = FX.State(),
			choice = HopHopQuestDB.setupChoice, drops = HopHopQuest.Get("qol.questDropChance"),
			reorder = mix["behavior.stepReorder"], live = mix["fork.liveOrder"], slow = mix["behavior.skipSlow"],
			opened = opened(), suggest = uistub.suggest, group = HopHopQuest.Get("behavior.groupQuests") }})"#
		),
		None,
		"",
	);
	assert_eq!(out["label"], "Skip install and use best settings");
	assert!(out["tip"].as_str().unwrap().starts_with("Turns Autopilot on"), "{out}");
	assert_eq!(out["closed"], true, "{out}");
	assert_eq!(out["state"], "on", "{out}");
	assert_eq!(out["choice"], "autopilot");
	assert_eq!(out["drops"], true, "the quiet helpers come with the Autopilot pick");
	assert_eq!(out["reorder"], true);
	assert_eq!(out["live"], false);
	assert_eq!(out["slow"], true);
	assert!(truthy(&out["suggest"]) && out["opened"] == out["suggest"], "the guide for the character opens: {out}");
	assert_eq!(out["group"], "skip", "an opinion answer is left alone");
}

#[test]
fn the_label_follows_the_first_install_on_every_page_and_skip_works_from_the_setup_page() {
	let out = run_with(
		&format!(
			r#"{BEST}
		stub.advance(3)
		local labels = {{ skip().Label:GetText() }}
		HopHopQuestWelcome.Next:Click()
		labels[2] = skip().Label:GetText()
		HopHopQuestWelcome.Next:Click()
		labels[3] = skip().Label:GetText()
		HopHopQuestWelcome.Back:Click()
		skip():Click()
		emit({{ labels = labels, closed = not shown(), state = FX.State() }})"#
		),
		None,
		"",
	);
	let want = "Skip install and use best settings";
	assert_eq!(out["labels"], json!([want, want, want]));
	assert_eq!(out["closed"], true);
	assert_eq!(out["state"], "on");
}

#[test]
fn skip_after_free_mode_ends_free_mode_and_does_not_start_it() {
	let out = run_with(
		&format!(
			r#"{BEST}
		local starts = 0
		HopHopQuest.Free = {{ IsOn = function() return false end, Start = function() starts = starts + 1 end }}
		stub.advance(3)
		HopHopQuestWelcome.Next:Click()
		card("Free mode"):Click()
		skip():Click()
		stub.advance(3)
		emit({{ on = FX.On(), starts = starts, choice = HopHopQuestDB.setupChoice }})"#
		),
		None,
		"",
	);
	assert_eq!(out, json!({ "on": true, "starts": 0, "choice": "autopilot" }));
}

#[test]
fn skip_writes_the_mix_again_over_a_change_by_hand() {
	let out = run_with(
		&format!(
			r#"{BEST}
		stub.advance(3)
		HopHopQuestWelcome.Next:Click()
		card("Custom"):Click()
		HopHopQuest.Set("behavior.skipSlow", false)
		local custom = FX.State()
		skip():Click()
		emit({{ custom = custom, state = FX.State(), slow = HopHopQuest.Get("behavior.skipSlow") }})"#
		),
		None,
		"",
	);
	assert_eq!(out, json!({ "custom": "customized", "state": "on", "slow": true }));
}

#[test]
fn install_opened_again_and_the_page_shown_alone_keep_the_plain_skip_that_changes_nothing() {
	let again = seen_account(
		&format!(
			r#"{BEST}
		HopHopQuest.UI.Welcome.Show()
		local label = skip().Label:GetText()
		skip():Click()
		emit({{ label = label, closed = not shown(), on = FX.On(), opened = opened() }})"#
		),
		"",
	);
	assert_eq!(again, json!({ "label": "Skip install", "closed": true, "on": false }), "{again}");
	// The same session, after a first Install closed: the account is still new, but Install is not its first any more.
	let same = run_with(
		&format!(
			r#"{BEST}
		stub.advance(3)
		HopHopQuestWelcome.Finish:Click()
		HopHopQuest.UI.Welcome.Show()
		local label = skip().Label:GetText()
		HopHopQuest.Set("behavior.fastestXp", false)
		skip():Click()
		emit({{ label = label, closed = not shown(), on = FX.On() }})"#
		),
		None,
		"",
	);
	assert_eq!(same, json!({ "label": "Skip install", "closed": true, "on": false }), "{same}");
}

#[test]
fn the_line_under_each_page_says_what_the_footer_s_skip_does() {
	let out = run_with(
		r#"
		stub.advance(3)
		HopHopQuestWelcome.Next:Click()
		local first = HopHopQuestWelcome.pages.setup.Body.Keep:GetText()
		HopHopQuestWelcome.Finish:Click()
		HopHopQuest.UI.Welcome.Show("setup")
		local again = HopHopQuestWelcome.pages.setup.Body.Keep:GetText()
		emit({ first = first, again = again })"#,
		None,
		"",
	);
	assert_eq!(out["first"], "Skip install and use best settings picks Autopilot and opens your guide.");
	assert_eq!(out["again"], "Skip install keeps these as they are.");
}

#[test]
fn the_questing_page_has_the_quest_tracker_row_and_best_settings_turns_the_hiding_on() {
	let out = run_with(
		r#"
		stub.advance(3)
		HopHopQuestWelcome.Next:Click()
		HopHopQuestWelcome.Next:Click()
		local row = HopHopQuestWelcome.Tracker
		local shownRow = row ~= nil and row:IsShown() or false
		row:Click()
		local off = HopHopQuest.Get("qol.hideQuestTracker")
		HopHopQuestWelcome.Skip:Click()
		emit({ key = "questing", shownRow = shownRow, off = off, best = HopHopQuest.Get("qol.hideQuestTracker") })"#,
		None,
		r#"HopHopQuest.RegisterDefaults("qol", { hideQuestTracker = true })"#,
	);
	assert_eq!(out["shownRow"], true, "{out}");
	assert_eq!(out["off"], false, "the row writes the real setting: {out}");
	assert_eq!(out["best"], true, "Best settings turns the hiding back on: {out}");
}

// A new account starts on the Aurora look; an account HopHopQuest knew keeps what it has; without the skin installed nothing is written.
// It runs at init, before a test script can name the skin addon, so the script marks it undone and runs it again.
const AURORA_INSTALLED: &str = r#"HopHopQuest.Theme.InstalledSkins = function() return { { addon = "HopHopQuest_Skins", ids = { "aurora" } } } end
HopHopQuestDB.skinStarted = nil
HopHopQuest.UI.NewAccountSkin.Start()
emit({ skin = HopHopQuest.Get("ui.skin"), done = HopHopQuestDB.skinStarted })"#;

#[test]
fn a_new_account_starts_on_aurora_and_an_account_hophopquest_knew_keeps_its_look() {
	let new = run_with(AURORA_INSTALLED, None, "");
	assert_eq!(new, json!({ "skin": "aurora", "done": true }));
	let known = seen_account(AURORA_INSTALLED, "");
	assert_eq!(known, json!({ "skin": "celestial", "done": true }), "nothing is written: the default look (Celestial since 0.5) stays");
	let picked = run_with(AURORA_INSTALLED, Some("HopHopQuestDB = { schema = 1, settings = { ui = { skin = \"halo\" } }, welcomeSeen = 1 }\nHopHopQuestCharDB = { schema = 1, welcomeSeen = 1 }"), "");
	assert_eq!(picked, json!({ "skin": "halo", "done": true }), "a pick is never replaced");
	let missing = run_with(
		r#"HopHopQuestDB.skinStarted = nil
		HopHopQuest.UI.NewAccountSkin.Start()
		emit({ skin = HopHopQuest.Get("ui.skin"), done = HopHopQuestDB.skinStarted })"#,
		None,
		"",
	);
	assert_eq!(missing, json!({ "skin": "celestial", "done": true }), "no Aurora installed, nothing written: the default look stays");
}
