//! The setup page of Install (addon/Polestar/UI/WelcomeSetup.lua, fork switch fork.setupPage): "How do you want to
//! level?", with Autopilot, Free mode and Custom. Page 2 of a new account's Install, with Autopilot set when the page
//! first shows; Free mode puts the old settings back, keeps quests accepted and handed in, and starts Free mode when
//! Install closes; Custom changes nothing and adds a page of the main switches, Autopilot first. An account that had
//! its Install sees the page alone, once, a while after login, with the mode in use marked and nothing changed by
//! closing it. The Autopilot mode also turns on the quiet helpers (kill counts on nameplates, drop chances on
//! tooltips) that still have their defaults; Free mode after it puts them back, and an account that picked a mode
//! before the helpers came keeps its settings.

use forge_addontest::{emitted, Addon, RunAddon};
use serde_json::{json, Value};

// Quests/QuestDB.lua registers the quiet helpers' settings (qol.nameplateIcons, qol.questDropChance).
const FILES: [&str; 4] = ["Core/Core.xml", "Theme/Theme.xml", "Quests/QuestDB.lua", "UI/UI.xml"];

const ACCOUNT_SEEN: &str = "PolestarDB = { schema = 1, settings = {}, welcomeSeen = 1 }";
const CHAR_SEEN: &str = "PolestarCharDB = { schema = 1, welcomeSeen = 1 }";

const HEAD: &str = r#"local savedSeen = PolestarDB and PolestarDB.welcomeSeen
local savedChar = PolestarCharDB and PolestarCharDB.welcomeSeen
uistub.install()
Polestar.DB().welcomeSeen = savedSeen
Polestar.CharState().welcomeSeen = savedChar"#;

const TAIL: &str = r#"stub.login()
local Wel = Polestar.UI.Welcome
FX = Polestar.FastestXP
function shown() return PolestarWelcome ~= nil and PolestarWelcome:IsShown() end
function key() return (Wel.Page()) end
function step() local _, at, n = Wel.Page(); return at .. " of " .. n end
-- The option cards of the group titled `title`: the names shown and the one picked.
function setup()
	for _, g in ipairs(PolestarWelcome.Groups) do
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
		addons: vec![Addon::files("Polestar", &FILES)],
		saved: saved.map(|s| ("Polestar".to_string(), s.to_string())).into_iter().collect(),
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
		PolestarWelcome.Next:Click()
		local names = {}
		for _, c in ipairs(setup().cards) do if c:IsShown() then names[#names + 1] = c.Name:GetText() end end
		local second = { key = key(), step = step(), on = FX.On(), state = FX.State(), picked = picked(), seen = PolestarDB.setupSeen == true }
		local hero = PolestarWelcome.pages.setup.Hero.Title:GetText()
		PolestarWelcome.Next:Click()
		emit({ first = first, second = second, hero = hero, names = names, third = key() })"#,
		None,
		"",
	);
	assert_eq!(out["first"], json!({ "key": "welcome", "on": false }), "nothing is set before the page shows");
	assert_eq!(out["second"], json!({ "key": "setup", "step": "2 of 6", "on": true, "state": "on", "picked": "Autopilot (recommended)", "seen": true }));
	assert_eq!(out["hero"], "How do you want to level?");
	assert_eq!(out["names"], json!(["Autopilot (recommended)", "Free mode", "Custom"]));
	assert_eq!(out["third"], "questing", "Custom is not picked, so its page is not in the list");
}

#[test]
fn custom_changes_nothing_and_adds_a_page_whose_rows_write_the_real_settings_autopilot_first() {
	let out = run_with(
		r#"
		stub.advance(3)
		PolestarWelcome.Next:Click()
		card("Custom"):Click()
		local after = { picked = picked(), step = step(), on = FX.On(), state = FX.State() }
		PolestarWelcome.Next:Click()
		local rows = Polestar.UI.WelcomeSetup.Rows()
		local page = key()
		local before = { grey = Polestar.Get("behavior.skipGrey"), slow = Polestar.Get("behavior.skipSlow") }
		rows[3]:Click() -- Skip grey and slow quests
		local row = { grey = Polestar.Get("behavior.skipGrey"), slow = Polestar.Get("behavior.skipSlow"), state = FX.State() }
		rows[1]:Click() -- Autopilot
		local auto = { on = FX.On(), slow = Polestar.Get("behavior.skipSlow") }
		PolestarWelcome.Back:Click()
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
		Polestar.Free = { IsOn = function() return false end, Start = function() starts = starts + 1 end }
		stub.advance(3)
		PolestarWelcome.Next:Click()
		local on = { on = FX.On(), slow = Polestar.Get("behavior.skipSlow") }
		Polestar.Set("behavior.autoAccept", false)
		card("Free mode"):Click()
		local free = { on = FX.On(), slow = Polestar.Get("behavior.skipSlow"), accept = Polestar.Get("behavior.autoAccept"),
			turnin = Polestar.Get("behavior.autoTurnin"), picked = picked(), step = step() }
		stub.advance(2)
		local open = starts
		PolestarWelcome:Hide()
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
		Polestar.Free = { IsOn = function() return false end, Start = function() starts = starts + 1 end }
		stub.advance(3)
		PolestarWelcome.Next:Click()
		card("Free mode"):Click()
		card("Autopilot (recommended)"):Click()
		PolestarWelcome:Hide()
		stub.advance(2)
		emit({ starts = starts, on = FX.On(), picked = Polestar.UI.WelcomeSetup.Choice() })"#,
		None,
		"",
	);
	assert_eq!(out, json!({ "starts": 0, "on": true, "picked": "autopilot" }));
}

#[test]
fn an_account_that_had_its_install_sees_the_page_alone_once_with_custom_marked_and_nothing_changed() {
	let out = seen_account(
		r#"
		-- The settings as saved, in one line, to see that closing the page writes none.
		local function saved()
			local out = {}
			for group, t in pairs(PolestarDB.settings) do
				for k, v in pairs(type(t) == "table" and t or {}) do out[#out + 1] = group .. "." .. k .. "=" .. tostring(v) end
			end
			table.sort(out)
			return table.concat(out, ",")
		end
		stub.advance(10)
		local early, before = shown(), saved()
		stub.advance(40)
		local up = { shown = shown(), key = key(), step = step(), picked = picked(), on = FX.On() }
		PolestarWelcome.Finish:Click()
		local closed = { shown = shown(), on = FX.On(), seen = PolestarDB.setupSeen == true, same = saved() == before }
		stub.advance(120)
		emit({ early = early, up = up, closed = closed, again = shown() })"#,
		"",
	);
	assert_eq!(out["early"], false, "it waits after login");
	assert_eq!(out["up"], json!({ "shown": true, "key": "setup", "step": "1 of 1", "picked": "Custom", "on": false }), "no pick of Custom, no switches page");
	assert_eq!(out["closed"], json!({ "shown": false, "on": false, "seen": true, "same": true }), "closing it changes nothing");
	assert_eq!(out["again"], false, "once for the account");
}

#[test]
fn an_account_with_autopilot_on_sees_autopilot_marked_and_custom_adds_the_rows_page() {
	let out = seen_account(
		r#"
		Polestar.Set("behavior.fastestXp", true)
		stub.advance(60)
		local up = { key = key(), picked = picked(), step = step() }
		card("Custom"):Click()
		emit({ up = up, custom = { picked = picked(), step = step() } })"#,
		"",
	);
	assert_eq!(out["up"], json!({ "key": "setup", "picked": "Autopilot (recommended)", "step": "1 of 1" }));
	assert_eq!(out["custom"], json!({ "picked": "Custom", "step": "1 of 2" }));
}

#[test]
fn the_page_waits_out_a_fight_and_never_shows_with_its_switch_off() {
	let fight = seen_account(
		r#"
		stub.advance(60)
		local during = shown()
		stub.inCombat = false
		stub.advance(20)
		emit({ during = during, after = shown() })"#,
		"stub.inCombat = true",
	);
	assert_eq!(fight, json!({ "during": false, "after": true }));
	let off = seen_account(
		r#"
		Polestar.Set("fork.setupPage", false)
		stub.advance(120)
		emit({ shown = shown(), seen = PolestarDB.setupSeen == true })"#,
		"",
	);
	assert_eq!(off, json!({ "shown": false, "seen": false }));
}

// The quiet helpers' settings, as one table to compare.
const HELPERS: &str = r#"function helpers()
	return { plates = Polestar.Get("qol.nameplateIcons"), drops = Polestar.Get("qol.questDropChance") }
end"#;

#[test]
fn the_autopilot_mode_turns_the_quiet_helpers_on_and_free_mode_puts_them_back() {
	let out = run_with(
		&format!(
			r#"{HELPERS}
		stub.advance(3)
		local before = helpers()
		PolestarWelcome.Next:Click()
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
	assert_eq!(out["before"], json!({ "plates": false, "drops": false }), "off until the page shows");
	assert_eq!(out["shown"], json!({ "plates": true, "drops": true }), "Autopilot is set when the page shows, with its helpers");
	assert_eq!(out["free"], json!({ "plates": false, "drops": false }), "Free mode puts them back");
	assert_eq!(out["custom"], json!({ "plates": false, "drops": false }), "Custom changes nothing");
	assert_eq!(out["again"], json!({ "plates": true, "drops": true }), "a new pick of Autopilot turns them on again");
	assert_eq!(out["kept"], json!({ "plates": true, "drops": true }), "Custom keeps what Autopilot set");
}

#[test]
fn a_helper_the_player_set_stays_as_it_is() {
	let out = run_with(
		&format!(
			r#"{HELPERS}
		Polestar.Set("qol.questDropChance", true)
		stub.advance(3)
		PolestarWelcome.Next:Click()
		local auto = helpers()
		Polestar.Set("qol.nameplateIcons", false)
		card("Free mode"):Click()
		emit({{ auto = auto, free = helpers() }})"#
		),
		None,
		"",
	);
	assert_eq!(out["auto"], json!({ "plates": true, "drops": true }));
	assert_eq!(out["free"], json!({ "plates": false, "drops": true }), "Free mode puts back only what Autopilot turned on");
}

#[test]
fn an_account_that_picked_a_mode_before_the_helpers_keeps_its_settings() {
	for choice in ["autopilot", "custom", "free"] {
		let out = run_with(
			&format!(
				r#"{HELPERS}
		Polestar.Set("behavior.fastestXp", true)
		stub.advance(60)
		local up = {{ shown = shown(), picked = picked() }}
		card("Autopilot (recommended)"):Click()
		emit({{ up = up, after = helpers(), on = FX.On(), mark = PolestarDB.setupHelpers }})"#
			),
			Some(&format!("PolestarDB = {{ schema = 1, settings = {{}}, welcomeSeen = 1, setupChoice = \"{choice}\" }}\n{CHAR_SEEN}")),
			"",
		);
		assert_eq!(out["after"], json!({ "plates": false, "drops": false }), "{choice}: the settings stay: {out}");
		assert_eq!(out["on"], true, "{choice}: {out}");
		assert_eq!(out["mark"], "kept", "{choice}: {out}");
	}
}
