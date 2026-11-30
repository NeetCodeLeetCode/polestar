//! The setup page of Install (addon/Polestar/UI/WelcomeSetup.lua, fork switch fork.setupPage): Recommended, Customize
//! and Power user. Page 2 of a new account's Install, with Recommended set when the page first shows; Customize adds a
//! page of the main choices; Power user puts the old settings back. An account that had its Install sees the page
//! alone, once, a while after login, with the choice in use marked and nothing changed by closing it.

use forge_addontest::{emitted, Addon, RunAddon};
use serde_json::{json, Value};

const FILES: [&str; 3] = ["Core/Core.xml", "Theme/Theme.xml", "UI/UI.xml"];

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
		if g.Title:GetText() == "Your setup" then return g end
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
fn a_new_account_gets_the_page_second_with_recommended_set_when_it_shows() {
	let out = run_with(
		r#"
		stub.advance(3)
		local first = { key = key(), on = FX.On() }
		PolestarWelcome.Next:Click()
		local second = { key = key(), step = step(), on = FX.On(), state = FX.State(), picked = picked(), seen = PolestarDB.setupSeen == true }
		PolestarWelcome.Next:Click()
		emit({ first = first, second = second, third = key() })"#,
		None,
		"",
	);
	assert_eq!(out["first"], json!({ "key": "welcome", "on": false }), "nothing is set before the page shows");
	assert_eq!(out["second"], json!({ "key": "setup", "step": "2 of 6", "on": true, "state": "on", "picked": "Recommended", "seen": true }));
	assert_eq!(out["third"], "questing", "Customize is not picked, so its page is not in the list");
}

#[test]
fn customize_keeps_autopilot_on_and_adds_a_page_whose_rows_write_the_real_settings() {
	let out = run_with(
		r#"
		stub.advance(3)
		PolestarWelcome.Next:Click()
		card("Customize"):Click()
		local after = { picked = picked(), step = step(), on = FX.On(), state = FX.State() }
		PolestarWelcome.Next:Click()
		local rows = Polestar.UI.WelcomeSetup.Rows()
		local page = key()
		local before = { grey = Polestar.Get("behavior.skipGrey"), slow = Polestar.Get("behavior.skipSlow") }
		rows[2]:Click() -- Skip grey and slow quests
		local row = { grey = Polestar.Get("behavior.skipGrey"), slow = Polestar.Get("behavior.skipSlow"), state = FX.State() }
		PolestarWelcome.Back:Click()
		emit({ after = after, page = page, count = #rows, before = before, row = row, picked = picked() })"#,
		None,
		"",
	);
	assert_eq!(out["after"], json!({ "picked": "Customize", "step": "2 of 7", "on": true, "state": "on" }));
	assert_eq!(out["page"], "setup-rows");
	assert_eq!(out["count"], 7);
	assert_eq!(out["before"], json!({ "grey": true, "slow": true }), "Autopilot wrote them");
	assert_eq!(out["row"], json!({ "grey": false, "slow": false, "state": "customized" }), "one row, two settings");
	assert_eq!(out["picked"], "Customize", "a changed row keeps Customize in use");
}

#[test]
fn power_user_turns_autopilot_off_and_puts_the_old_settings_back() {
	let out = run_with(
		r#"
		stub.advance(3)
		PolestarWelcome.Next:Click()
		local on = { on = FX.On(), slow = Polestar.Get("behavior.skipSlow") }
		card("Power user"):Click()
		emit({ on = on, off = { on = FX.On(), slow = Polestar.Get("behavior.skipSlow"), picked = picked(), step = step() } })"#,
		None,
		"",
	);
	assert_eq!(out["on"], json!({ "on": true, "slow": true }));
	assert_eq!(out["off"], json!({ "on": false, "slow": false, "picked": "Power user", "step": "2 of 6" }));
}

#[test]
fn an_account_that_had_its_install_sees_the_page_alone_once_with_power_user_marked_and_nothing_changed() {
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
	assert_eq!(out["up"], json!({ "shown": true, "key": "setup", "step": "1 of 1", "picked": "Power user", "on": false }));
	assert_eq!(out["closed"], json!({ "shown": false, "on": false, "seen": true, "same": true }), "closing it changes nothing");
	assert_eq!(out["again"], false, "once for the account");
}

#[test]
fn an_account_with_autopilot_on_sees_recommended_marked_and_customize_adds_the_rows_page() {
	let out = seen_account(
		r#"
		Polestar.Set("behavior.fastestXp", true)
		stub.advance(60)
		local up = { key = key(), picked = picked(), step = step() }
		card("Customize"):Click()
		emit({ up = up, custom = { picked = picked(), step = step() } })"#,
		"",
	);
	assert_eq!(out["up"], json!({ "key": "setup", "picked": "Recommended", "step": "1 of 1" }));
	assert_eq!(out["custom"], json!({ "picked": "Customize", "step": "1 of 2" }));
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
