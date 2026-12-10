//! The update notices (addon/HopHopQuest/Core/Update.lua, UI/UpdateCard.lua) against the real Core + Theme + UI
//! manifests and the fake Engine of tests/lua/stub_ui.lua: the card on the guide window at every login while a
//! newer build is known (another player's build number: the party's unit message, the guild hello or a probe),
//! "Got it" for a day, the stronger words and no way out two or more builds behind, never in combat, in an instance or the first two
//! minutes of a fresh install; the guide window's line; the old-build line when nothing is known; the report
//! window's warning. The guild hello runs over the party stub's addon channel.

use forge_addontest::{emitted, Addon, RunAddon};
use serde_json::{json, Value};

const FILES: [&str; 3] = ["Core/Core.xml", "Theme/Theme.xml", "UI/UI.xml"];
/// stub.epoch: the tests' "now" at load.
const EPOCH: i64 = 1_791_000_000;
const DAY: i64 = 86_400;

// This build is number 23 (0.3.6), from its TOC (`before`): the next build is 24, two ahead is 25.
const HEAD: &str = r#"uistub.install()
local U, UC, CT, GF = HopHopQuest.Update, HopHopQuest.UI.UpdateCard, HopHopQuest.UI.ClassToast, HopHopQuest.UI.GuideFrame
local function card()
	local f = CT.frame
	if not (f and f:IsShown() and CT.current and CT.current.update) then return false end
	return { head = f.Head:GetText(), title = f.Title:GetText(), line = f.Giver:GetText(), how = f.Route:GetText(),
		act = f.Act:IsShown() and f.Act.Label:GetText() or false, later = f.Later:IsShown() and f.Later.Label:GetText() or false }
end
local function banner()
	local B = GF.parts.banner
	if not (B:IsShown() and B.psKind == "update") then return false end
	return { text = B.Text:GetText(), link = B.Jump.Label:GetText(), close = B.Close:IsShown() }
end
-- A player on build n was heard.
local function known(n) U.NotePeer(n) end"#;

/// An account from before (no fresh install), with `settings` and `extra` fields in HopHopQuestDB.
fn account(settings: &str, extra: &str) -> Option<String> {
	Some(format!("HopHopQuestDB = {{ schema = 1, settings = {{ {settings} }}, welcomeSeen = 1, {extra} }}"))
}

fn run(script: &str, saved: Option<String>) -> Vec<Value> {
	emitted(&RunAddon {
		stubs: vec!["stub_ui.lua"],
		// Every folder of ours says 0.3.6, so the install check finds no mixed versions; this build is number 23.
		before: META.into(),
		addons: vec![Addon::files("HopHopQuest", &FILES)],
		saved: saved.map(|s| ("HopHopQuest".to_string(), s)).into_iter().collect(),
		script: format!("{HEAD}\n{script}"),
		..Default::default()
	})
}

const META: &str = r#"setmetatable(stub.addonMeta, { __index = function() return { Version = "0.3.6", ["X-Build-Number"] = "23" } end })"#;
const HOW: &str = "Install the newest HopHopQuest from where you got this one, then restart the game or /reload.";

#[test]
fn a_players_newer_build_makes_the_card_show_10_seconds_after_login_and_the_line_stay() {
	let out = run(
		r#"
		known(24)
		stub.login()
		stub.advance(9)
		emit({ early = card() })
		stub.advance(2)
		emit(card())
		emit(banner())
		emit({ shown = HopHopQuestDB.update.shown, ago = time() - HopHopQuestDB.update.shownAt })
		-- The close button: gone until the next login; the line stays.
		CT.frame.Close:Click()
		stub.advance(60)
		emit({ again = card(), line = banner() ~= false })"#,
		account("", ""),
	);
	assert_eq!(out[0], json!({ "early": false }), "not before DELAY");
	assert_eq!(
		out[1],
		json!({ "head": "HopHopQuest update", "title": "HopHopQuest build 24 is out", "line": "You're on build 23.", "how": HOW,
			"act": false, "later": "Got it" })
	);
	assert_eq!(out[2], json!({ "text": "HopHopQuest build 24 is out: you're on build 23.", "link": "Update", "close": true }));
	assert_eq!(out[3]["shown"], 24);
	assert!((0..=2).contains(&out[3]["ago"].as_i64().unwrap()), "marked when it showed: {}", out[3]["ago"]);
	assert_eq!(out[4], json!({ "again": false, "line": true }));
	// The next login, the card shown before: it shows again, Got it or not.
	let next = run(
		r#"known(24); stub.login(); stub.advance(11); emit({ card = card() ~= false })"#,
		account("", &format!("update = {{ shown = 24, shownAt = {} }}", EPOCH - 3600)),
	);
	assert_eq!(next[0], json!({ "card": true }), "at every login while a newer build is known");
}

#[test]
fn got_it_keeps_the_card_away_for_a_day_and_the_line_stays() {
	let out = run(
		r#"
		known(24)
		stub.login()
		stub.advance(11)
		CT.frame.Later:Click()
		emit({ card = card(), snooze = HopHopQuestDB.update.snooze - time(), line = banner() ~= false })"#,
		account("", ""),
	);
	assert_eq!(out[0], json!({ "card": false, "snooze": DAY, "line": true }));
	let snoozed = run(
		r#"known(24); stub.login(); stub.advance(11); emit({ card = card(), line = banner() ~= false })"#,
		account("", &format!("update = {{ snooze = {} }}", EPOCH + 3600)),
	);
	assert_eq!(snoozed[0], json!({ "card": false, "line": true }), "within the day: no card");
	let after = run(r#"known(24); stub.login(); stub.advance(11); emit({ card = card() ~= false })"#, account("", &format!("update = {{ snooze = {} }}", EPOCH - 60)));
	assert_eq!(after[0], json!({ "card": true }), "a day later it is back");
}

#[test]
fn the_same_or_an_older_build_says_nothing_and_a_build_first_run_three_weeks_ago_gets_the_old_build_line() {
	let script = r#"
		stub.login()
		stub.advance(11)
		emit({ card = card(), line = banner(), notice = U.Notice() or false })"#;
	let thirty_days = format!("update = {{ since = {{ build = \"23\", at = {} }} }}", EPOCH - 30 * DAY);
	let older = run(&format!("known(22); known(23){script}"), account("", ""));
	assert_eq!(older[0], json!({ "card": false, "line": false, "notice": false }), "the same or an older build is no news");
	// Nothing knows, and this build was first run 30 days ago: the line, no card.
	let old = run(script, account("", &thirty_days));
	assert_eq!(old[0]["card"], false);
	assert_eq!(old[0]["line"], json!({ "text": "This HopHopQuest is 4 weeks old: updates come often, check for a newer one.", "link": "How to update", "close": true }));
	// A build first run 20 days ago: nothing yet.
	let young = run(script, account("", &format!("update = {{ since = {{ build = \"23\", at = {} }} }}", EPOCH - 20 * DAY)));
	assert_eq!(young[0], json!({ "card": false, "line": false, "notice": false }));
	// A saved "peer" from before build numbers (a version string) counts for nothing.
	let legacy = run(script, account("", &format!("update = {{ peer = \"0.4.5.1\", peerAt = {}, shown = \"0.4.5.1\" }}", EPOCH - DAY)));
	assert_eq!(legacy[0], json!({ "card": false, "line": false, "notice": false }), "a version string is no build number");
}

#[test]
fn a_peers_newer_build_shows_the_card_dev_builds_version_strings_and_made_up_numbers_do_not() {
	let out = run(
		r#"
		stub.login()
		stub.advance(11)
		emit({ before = card() })
		emit({ dev = U.NotePeer("dev"), version = U.NotePeer("0.3.8"), fraction = U.NotePeer(24.5), zero = U.NotePeer(0), far = U.NotePeer(524),
			huge = U.NotePeer(999999), older = U.NotePeer(22), same = U.NotePeer(23), junk = U.NotePeer("24; x"), none = U.NotePeer(nil) })
		emit({ still = card(), line = banner() })
		local ok = U.NotePeer(24)
		stub.advance(2)
		emit({ ok = ok, card = card(), line = banner(), peer = HopHopQuestDB.update.peer })"#,
		account("", ""),
	);
	assert_eq!(out[0], json!({ "before": false }));
	assert_eq!(
		out[1],
		json!({ "dev": false, "version": false, "fraction": false, "zero": false, "far": false, "huge": false, "older": false, "same": false, "junk": false, "none": false })
	);
	assert_eq!(out[2], json!({ "still": false, "line": false }));
	assert_eq!(out[3]["ok"], true);
	assert_eq!(
		out[3]["card"],
		json!({ "head": "HopHopQuest update", "title": "HopHopQuest build 24 is out", "line": "You're on build 23.", "how": HOW, "act": false, "later": "Got it" }),
		"heard during the session: the card then"
	);
	assert_eq!(out[3]["line"]["text"], "HopHopQuest build 24 is out: you're on build 23.");
	assert_eq!(out[3]["peer"], 24);
	// Kept for PEER_DAYS: a week later it no longer counts.
	let kept = run("stub.login(); stub.advance(11); emit({ card = card() ~= false })", account("", &format!("update = {{ peer = 24, peerAt = {} }}", EPOCH - 2 * DAY)));
	assert_eq!(kept[0], json!({ "card": true }));
	let expired = run("stub.login(); stub.advance(11); emit({ card = card() ~= false })", account("", &format!("update = {{ peer = 24, peerAt = {} }}", EPOCH - 8 * DAY)));
	assert_eq!(expired[0], json!({ "card": false }));
}

// The same upstream version on every zip: a ClientInfo.lua of a companion app that knows only Polestar's versions
// never tells a HopHopQuest build, and a build with no number hears nothing and says nothing.
#[test]
fn a_companion_apps_file_tells_no_build_and_a_build_with_no_number_stays_silent() {
	let out = run(
		r#"
		HopHopQuestClientInfo = { latest = "0.4.6", released = time() - 86400, checked = time(), releases = { "0.4.6", "0.4.5.1" } }
		stub.login()
		stub.advance(11)
		emit({ card = card(), notice = U.Notice() or false })"#,
		account("", ""),
	);
	assert_eq!(out[0], json!({ "card": false, "notice": false }));
	let dev = emitted(&RunAddon {
		stubs: vec!["stub_ui.lua"],
		before: r#"setmetatable(stub.addonMeta, { __index = function() return { Version = "0.4.5.1" } end })"#.into(),
		addons: vec![Addon::files("HopHopQuest", &FILES)],
		saved: account("", "update = { peer = 24, peerAt = 1790900000 }").map(|s| ("HopHopQuest".to_string(), s)).into_iter().collect(),
		script: format!("{HEAD}\nstub.login(); stub.advance(11); emit({{ mine = U.Mine() or false, heard = U.NotePeer(30), notice = U.Notice() or false, card = card() }})"),
		..Default::default()
	});
	assert_eq!(dev[0], json!({ "mine": false, "heard": false, "notice": false, "card": false }), "no X-Build-Number: nothing known, nothing said");
}

#[test]
fn two_builds_behind_says_so_cannot_be_closed_and_still_shows_with_the_option_off_once_a_day() {
	let off = "update = { card = false }";
	let out = run(
		r#"
		known(25)
		stub.login()
		stub.advance(11)
		emit(card())
		emit(banner())
		GF.DismissBanner()
		emit({ line = banner() ~= false })"#,
		account(off, ""),
	);
	assert_eq!(out[0]["line"], "You're on build 23, 2 builds behind: fixes for the quests and arrow issues players report are in the newer builds.");
	assert_eq!(out[0]["title"], "HopHopQuest build 25 is out");
	assert_eq!(out[1], json!({ "text": "HopHopQuest build 25 is out: you're on build 23, 2 builds behind.", "link": "Update", "close": false }));
	assert_eq!(out[2], json!({ "line": true }), "not closable two behind");
	// Shown an hour ago with the option off: not again today; the line stays.
	let today = run(
		r#"known(25); stub.login(); stub.advance(11); emit({ card = card(), line = banner() ~= false })"#,
		account(off, &format!("update = {{ shownAt = {} }}", EPOCH - 3600)),
	);
	assert_eq!(today[0], json!({ "card": false, "line": true }));
	// One behind with the option off: neither.
	let one = run(r#"known(24); stub.login(); stub.advance(11); emit({ card = card(), line = banner() })"#, account(off, ""));
	assert_eq!(one[0], json!({ "card": false, "line": false }));
	// The numbers say how far: build 23 to build 25 is 2.
	let numbers = run(r#"stub.login(); U.NotePeer(25); stub.advance(11); emit({ behind = select(2, U.Latest()), line = banner() })"#, account("", ""));
	assert_eq!(numbers[0]["behind"], 2);
	assert_eq!(numbers[0]["line"]["close"], false);
}

#[test]
fn it_waits_out_combat_an_instance_and_a_fresh_installs_first_two_minutes() {
	let combat = run(
		r#"
		known(24)
		stub.inCombat = true
		stub.login()
		stub.advance(11)
		emit({ during = card() })
		stub.inCombat = false
		stub.fire("PLAYER_REGEN_ENABLED")
		stub.advance(2)
		emit({ after = card() ~= false })"#,
		account("", ""),
	);
	assert_eq!(combat, vec![json!({ "during": false }), json!({ "after": true })]);
	let instance = run(
		r#"
		known(24)
		uistub.instance = "party"
		stub.login()
		stub.advance(11)
		emit({ during = card() })
		uistub.instance = nil
		stub.fire("PLAYER_ENTERING_WORLD")
		stub.advance(2)
		emit({ after = card() ~= false })"#,
		account("", ""),
	);
	assert_eq!(instance, vec![json!({ "during": false }), json!({ "after": true })]);
	// A fresh install (no saved HopHopQuestDB): nothing for two minutes, then the card.
	let fresh = run(
		r#"
		known(24)
		stub.login()
		stub.advance(11)
		emit({ early = card() })
		stub.advance(114)
		emit({ after = card() ~= false })"#,
		None,
	);
	assert_eq!(fresh, vec![json!({ "early": false }), json!({ "after": true })]);
}

// The login check lays the guide window out again only when the line would read otherwise: nothing known, or
// the line already showing what is known, costs no layout (a layout redraws the whole window; ui-journey.rs's
// position updates count them). A newer build heard later does lay it out.
#[test]
fn the_login_check_lays_the_guide_window_out_only_when_the_line_changes() {
	let script = r#"
		local GF2, layouts = HopHopQuest.UI.GuideFrame, 0
		-- A window with room to spare for the update card above it: the card takes no room from the goals (#1066).
		HopHopQuest.Set("ui.maxHeight", 0.9)
		local layout = GF2.Layout
		GF2.Layout = function(...) layouts = layouts + 1; return layout(...) end
		stub.login()
		uistub.setGuide(uistub.elwynn, 3)
		layouts = 0
		stub.advance(11)
		local quiet = layouts
		U.NotePeer(25)
		emit({ quiet = quiet, heard = layouts, line = banner() ~= false })"#;
	let nothing = run(script, account("", ""));
	assert_eq!(nothing[0], json!({ "quiet": 0, "heard": 1, "line": true }), "nothing known at login: no layout; build 25 heard: one");
	let known = run(&format!(r#"known(24){script}"#), account("", ""));
	assert_eq!(known[0]["quiet"], 0, "the line already says build 24: no layout at the login check");
}

#[test]
fn the_card_has_no_whats_new_button_and_the_lines_update_brings_the_card_back() {
	let out = run(
		r#"
		known(24)
		stub.login()
		stub.advance(11)
		emit({ act = CT.frame.Act:IsShown(), copy = HopHopQuestCopy ~= nil and HopHopQuestCopy:IsShown() })
		CT.frame.Close:Click()
		GF.parts.banner.Jump:Click()
		emit({ back = card() ~= false })
		-- /hophopquest update does the same.
		CT.Hide()
		HopHopQuest.RunCommand("update")
		emit({ command = card() ~= false })"#,
		account("", ""),
	);
	assert_eq!(out[0], json!({ "act": false, "copy": false }), "no release page of our own to point at: no link out");
	assert_eq!(out[1], json!({ "back": true }));
	assert_eq!(out[2], json!({ "command": true }));
}

#[test]
fn the_report_window_asks_an_old_hophopquest_to_update_first_and_its_version_says_outdated() {
	let out = run(
		r#"
		stub.login()
		HopHopQuest.UI.ShowReport()
		emit({ note = HopHopQuestReport.Outdated:IsShown(), first = HopHopQuest.UI.Report.Details().lines[1] })
		HopHopQuestReport:Hide()
		known(24)
		HopHopQuest.UI.ShowReport()
		emit({ note = HopHopQuestReport.Outdated:IsShown() and HopHopQuestReport.Outdated:GetText(), first = HopHopQuest.UI.Report.Details().lines[1] })"#,
		account("", ""),
	);
	assert_eq!(out[0]["note"], false);
	assert!(out[0]["first"].as_str().unwrap().starts_with("HopHopQuest 0.3.6 Beta \u{b7} "), "{}", out[0]["first"]);
	assert_eq!(out[1]["note"], "You're on an old HopHopQuest (0.3.6, build 23): please update first, your problem may already be fixed.");
	assert!(out[1]["first"].as_str().unwrap().starts_with("HopHopQuest 0.3.6 Beta (outdated: latest build 24) \u{b7} "), "{}", out[1]["first"]);
}

// The guild hello: Core alone, the party stub's addon channel, a guild.
fn guild(script: &str, share: bool) -> Vec<Value> {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua", "stub_party.lua"],
		before: META.into(),
		addons: vec![Addon::files("HopHopQuest", &["Core/Core.xml"])],
		saved: vec![("HopHopQuest".to_string(), format!("HopHopQuestDB = {{ schema = 1, settings = {{ party = {{ share = {share} }} }} }}"))],
		login: true,
		script: format!(
			r#"IsInGuild = function() return true end
HopHopQuest.Update.ReplyDelay = function() return 5 end
local p, U = stub.party, HopHopQuest.Update
local function guildSent()
	local out = {{}}
	for _, m in ipairs(p.sent) do if m.chatType == "GUILD" then out[#out + 1] = m.prefix .. " " .. m.text end end
	p.sent = {{}}
	return out
end
{script}"#
		),
		..Default::default()
	})
}

#[test]
fn the_guild_hello_says_the_build_once_a_newer_member_answers_once_and_a_newer_answer_counts() {
	let out = guild(
		r#"
		stub.advance(21)
		emit(guildSent())
		-- An older member logs in: we answer after a moment.
		p.receive("Ana-TestRealm", "1H|n=22", "GUILD")
		stub.advance(6)
		emit(guildSent())
		-- Another within REPLY_GAP: no answer.
		p.receive("Ben-TestRealm", "1H|n=21", "GUILD")
		stub.advance(6)
		emit(guildSent())
		-- Later, someone answers first with ours: ours is dropped.
		stub.advance(300)
		p.receive("Cy-TestRealm", "1H|n=22", "GUILD")
		p.receive("Dee-TestRealm", "1Y|n=23", "GUILD")
		stub.advance(6)
		emit(guildSent())
		-- The old form, a version with no "n=", says nothing.
		p.receive("Old-TestRealm", "1Y|0.9.0", "GUILD")
		-- A newer member's answer is a peer's build; a party message on the guild channel is not ours to read.
		p.receive("Eve-TestRealm", "1Y|n=24", "GUILD")
		emit({ latest = U.Latest() or false, helloAt = HopHopQuestDB.update.helloAt ~= nil })"#,
		true,
	);
	assert_eq!(out[0], json!(["HopHopQuest 1H|n=23"]), "once, HELLO_DELAY seconds after login");
	assert_eq!(out[1], json!(["HopHopQuest 1Y|n=23"]));
	// An empty Lua table is emitted as {}.
	assert_eq!(out[2], json!({}), "at most one answer per REPLY_GAP");
	assert_eq!(out[3], json!({}), "Dee already answered with our build");
	assert_eq!(out[4], json!({ "latest": 24, "helloAt": true }));
	// Party sharing off: nothing goes out, what comes in still counts.
	let off = guild(
		r#"
		stub.advance(21)
		p.receive("Ana-TestRealm", "1H|n=22", "GUILD")
		stub.advance(6)
		p.receive("Eve-TestRealm", "1Y|n=24", "GUILD")
		emit({ sent = guildSent(), latest = U.Latest() or false })"#,
		false,
	);
	assert_eq!(off[0], json!({ "sent": {}, "latest": 24 }));
}

// The build probe: Core alone, the party stub's strangers (tests/lua/stub_party.lua `p.stranger`) and its
// addon channel, this build 23 from its TOC, the player a Forever character with a surname.
fn probe_run(script: &str, share: bool, extra: &str) -> Vec<Value> {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua", "stub_party.lua"],
		before: META.into(),
		addons: vec![Addon::files("HopHopQuest", &["Core/Core.xml"])],
		saved: vec![("HopHopQuest".to_string(), format!("HopHopQuestDB = {{ schema = 1, settings = {{ party = {{ share = {share} }} }}, {extra} }}"))],
		login: true,
		script: format!("{PROBE_HEAD}\n{script}"),
	})
}

fn probe(script: &str) -> Vec<Value> {
	probe_run(script, true, "")
}

const PROBE_HEAD: &str = r#"local p, U, w = stub.party, HopHopQuest.Update, stub.world
local baseName = UnitName
function UnitName(unit) if unit == "player" then return "Testchar", "Brightwood" end return baseName(unit) end
local function whispers()
	local out = {}
	for _, m in ipairs(p.sent) do if m.chatType == "WHISPER" then out[#out + 1] = m.text .. " > " .. tostring(m.target) end end
	p.sent = {}
	return out
end
local n = 0
-- A stranger at `unit` (a new GUID each), then the event that shows them.
local function meet(unit, facts)
	n = n + 1
	facts = facts or {}
	facts.name, facts.surname = facts.name or ("Pl" .. string.char(96 + n)), facts.surname or "Smith"
	facts.faction, facts.guid = facts.faction or "Alliance", facts.guid or ("Player-1-000" .. n)
	p.stranger(unit, facts)
	if unit == "target" then stub.fire("PLAYER_TARGET_CHANGED")
	elseif unit == "mouseover" then stub.fire("UPDATE_MOUSEOVER_UNIT")
	else stub.fire("NAME_PLATE_UNIT_ADDED", unit) end
	stub.advance(0.2)
	return facts
end
local function hear(sender, text) p.receive(sender, text, "WHISPER") end"#;

#[test]
fn a_player_of_your_faction_you_target_gets_one_tagged_whisper_probe_after_the_clients_whisper_check() {
	let out = probe(
		r#"
		local a = meet("target", { name = "Ana" })
		emit({ checks = p.checks, sent = whispers(), probed = HopHopQuestDB.update.probed["Ana Smith"] ~= nil })
		stub.advance(31)
		meet("target", a)
		meet("mouseover", a)
		emit({ again = whispers(), checks = #p.checks })
		meet("nameplate3")
		emit({ plate = whispers() })"#,
	);
	assert_eq!(out[0], json!({ "checks": ["Player-1-0001"], "sent": ["PSV2?23 > Ana Smith"], "probed": true }), "named as the game's Whisper names her");
	assert_eq!(out[1], json!({ "again": {}, "checks": 1 }), "once per player");
	assert_eq!(out[2], json!({ "plate": {} }), "a nameplate is no trigger (they flood in crowds)");
	// Probed 6 days ago (saved): not again; 8 days ago: again.
	let recent = probe_run(r#"meet("target", { name = "Ana" }); emit(whispers())"#, true, &format!("update = {{ probed = {{ [\"Ana Smith\"] = {} }} }}", EPOCH - 6 * DAY));
	assert_eq!(recent[0], json!({}));
	let week = probe_run(r#"meet("target", { name = "Ana" }); emit(whispers())"#, true, &format!("update = {{ probed = {{ [\"Ana Smith\"] = {} }} }}", EPOCH - 8 * DAY));
	assert_eq!(week[0], json!(["PSV2?23 > Ana Smith"]));
}

#[test]
fn probes_go_one_per_10_seconds_up_to_the_sessions_limit_and_the_saved_players_are_capped() {
	let out = probe(
		r#"
		U.PROBE_KEEP = 2
		meet("target"); local first = #whispers()
		stub.advance(3); meet("mouseover"); local gap = #whispers()
		stub.advance(30); meet("mouseover"); local later = #whispers()
		U.PROBE_SESSION = 3
		stub.advance(31); meet("target"); local third = #whispers()
		local kept = {}
		for k in pairs(HopHopQuestDB.update.probed) do kept[#kept + 1] = k end
		table.sort(kept)
		stub.advance(31); meet("target"); local fourth = #whispers()
		emit({ first = first, gap = gap, later = later, third = third, fourth = fourth, kept = kept })"#,
	);
	assert_eq!(
		out[0],
		json!({ "first": 1, "gap": 0, "later": 1, "third": 1, "fourth": 0, "kept": ["Plc Smith", "Pld Smith"] }),
		"3 s after one: none (30 s apart); the session's last still goes out after its whisper check; the oldest saved player goes"
	);
}

#[test]
fn no_probe_to_the_other_faction_your_group_or_guild_a_hidden_name_in_instances_combat_or_lockdown() {
	let out = probe(
		r#"
		local out = {}
		local function try(label, facts, setup, undo)
			if setup then setup() end
			stub.advance(31)
			meet("target", facts)
			out[label] = #whispers()
			if undo then undo() end
		end
		try("horde", { faction = "Horde" })
		try("grouped", { grouped = true })
		try("guild", { guild = true })
		try("secret", { secret = true })
		try("instance", nil, function() w.inInstance = true end, function() w.inInstance = false end)
		try("combat", nil, function() stub.inCombat = true end, function() stub.inCombat = false end)
		try("lockdown", nil, function() p.lockdown = true end, function() p.lockdown = false end)
		try("wrongFaction", { guid = "Player-1-0999" }, function() p.whisperStatus["Player-1-0999"] = 3 end)
		try("ok", nil)
		C_ChatInfo.RequestCanLocalWhisperTarget = nil
		try("noCheck", nil)
		emit(out)"#,
	);
	assert_eq!(
		out[0],
		json!({ "horde": 0, "grouped": 0, "guild": 0, "secret": 0, "instance": 0, "combat": 0, "lockdown": 0, "wrongFaction": 0, "ok": 1, "noCheck": 1 }),
		"the client's check saying WrongFaction stops it; a client without the check sends at once"
	);
	let off = probe_run(r#"meet("target"); emit({ sent = whispers(), checks = #p.checks })"#, false, "");
	assert_eq!(off[0], json!({ "sent": {}, "checks": 0 }), "party sharing off: no probes");
}

#[test]
fn a_probe_is_answered_after_a_moment_once_a_minute_per_sender_never_an_answer_an_echo_or_another_channel() {
	let out = probe(
		r#"
		hear("Bob Stone-TestRealm", "PSV2?22")
		local now = whispers()
		stub.advance(3)
		local later = whispers()
		hear("Bob Stone-TestRealm", "PSV2?22")
		stub.advance(3)
		local again = whispers()
		stub.advance(61)
		hear("Bob Stone-TestRealm", "PSV2?22")
		stub.advance(3)
		local minute = whispers()
		hear("Testchar Brightwood-TestRealm", "PSV2?22")
		hear("Cy Hill-TestRealm", "PSV2=22")
		hear("Dee Moor-TestRealm", "1H|n=22")
		hear("Eve Dale-TestRealm", "PSV2?24")
		p.receive("Fay Rook-TestRealm", "PSV2?22", "PARTY")
		stub.advance(3)
		emit({ now = now, later = later, again = again, minute = minute, rest = whispers(), latest = U.Latest() or false })"#,
	);
	assert_eq!(
		out[0],
		json!({ "now": {}, "later": ["PSV2=23 > Bob Stone-TestRealm"], "again": {}, "minute": ["PSV2=23 > Bob Stone-TestRealm"],
			"rest": ["PSV2=23 > Eve Dale-TestRealm"], "latest": false }),
		"to the sender's own string; not our echo, a reply, a party hello or a party-channel probe; a probe's own version never counts"
	);
	let off = probe_run(r#"hear("Bob Stone-TestRealm", "PSV2?22"); stub.advance(3); emit({ sent = #p.sent })"#, false, "");
	assert_eq!(off[0], json!({ "sent": 0 }), "party sharing off: no answer");
}

#[test]
fn malformed_probe_messages_are_dropped_and_build_numbers_are_whole_and_capped() {
	let out = probe(
		r#"
		for _, t in ipairs({ "PSV2?24x", "PSV2?0000000", "PSV2?0", "PSV2?1000000", "PSV1?24", "PSV1?0.3.7", "V?24", "PSV2?24-rc1", "PSV2?",
			"PSV2?dev", "psv2?24", "PSV2!24", "PSV2?24|x", "PSV2?2.4", "PSV2?-24", "PSV2?0.3.7" }) do
			hear("Bob Stone-TestRealm", t)
		end
		stub.advance(3)
		emit({ sent = whispers(), parse = { U.ParseProbe("PSV2=024") }, cap = { U.ParseProbe("PSV2?999999") }, small = { U.ParseProbe("PSV2?1") } })"#,
	);
	assert_eq!(
		out[0],
		json!({ "sent": {}, "parse": ["=", 24], "cap": ["?", 999999], "small": ["?", 1] }),
		"over six digits, zero, another tag, a version, a pre-release, a fraction, a pipe: nothing answered"
	);
}

#[test]
fn only_answers_to_our_own_probes_count_and_a_newer_build_needs_two_players() {
	let out = probe(
		r#"
		local ana = meet("target", { name = "Ana" })
		whispers()
		hear("Ana Smith-TestRealm", "PSV2=24")
		local one = { latest = U.Latest() or false, heard = HopHopQuestDB.update.heard["Ana Smith"] and HopHopQuestDB.update.heard["Ana Smith"].v }
		hear("Ana Smith-TestRealm", "PSV2=25")
		hear("Zed Fox-TestRealm", "PSV2=25")
		local spoof = { latest = U.Latest() or false, ana = HopHopQuestDB.update.heard["Ana Smith"].v, zed = HopHopQuestDB.update.heard["Zed Fox"] or false }
		stub.advance(31)
		meet("target", { name = "Bob" })
		stub.advance(61)
		hear("Bob Smith-TestRealm", "PSV2=25")
		local late = { latest = U.Latest() or false, bob = HopHopQuestDB.update.heard["Bob Smith"] or false }
		meet("target", { name = "Cy" })
		whispers()
		hear("Cy Smith-TestRealm", "PSV2=25")
		local two = { latest = U.Latest() or false, peer = HopHopQuestDB.update.peer }
		stub.advance(31)
		meet("target")
		emit({ one = one, spoof = spoof, late = late, two = two, probes = whispers() })"#,
	);
	let o = &out[0];
	assert_eq!(o["one"], json!({ "latest": false, "heard": 24 }), "one player's answer is kept, not told");
	assert_eq!(o["spoof"], json!({ "latest": false, "ana": 24, "zed": false }), "one answer per probe; an unasked answer is ignored");
	assert_eq!(o["late"], json!({ "latest": false, "bob": false }), "an answer after 60 s is ignored");
	assert_eq!(o["two"], json!({ "latest": 24, "peer": 24 }), "two players: the lower of their two builds");
	assert_eq!(o["probes"], json!({}), "a newer build known: no more probes");
	let single = probe(
		r#"
		meet("target", { name = "Ana" })
		hear("Ana Smith-TestRealm", "PSV2=27")
		stub.advance(31)
		meet("target", { name = "Bob" })
		hear("Bob Smith-TestRealm", "PSV2=23")
		emit({ latest = U.Latest() or false, heard = HopHopQuestDB.update.heard and HopHopQuestDB.update.heard["Ana Smith"] and HopHopQuestDB.update.heard["Ana Smith"].v or false, bob = HopHopQuestDB.update.heard["Bob Smith"] or false })"#,
	);
	assert_eq!(single[0], json!({ "latest": false, "heard": 27, "bob": false }), "a single spoofed answer raises nothing; ours is no news");
}

#[test]
fn a_refused_probe_or_answer_is_skipped_quietly_and_not_tried_again() {
	let out = probe(
		r#"
		stub.messages = {}
		p.result = 12
		meet("target", { name = "Ana" })
		local a = { sent = #whispers(), probed = HopHopQuestDB.update.probed["Ana Smith"] ~= nil }
		p.result = 3
		stub.advance(31)
		meet("target")
		p.result = 11
		hear("Bob Stone-TestRealm", "PSV2?22")
		stub.advance(3)
		emit({ a = a, b = #whispers(), messages = #stub.messages })"#,
	);
	assert_eq!(out[0], json!({ "a": { "sent": 1, "probed": true }, "b": 2, "messages": 0 }), "one attempt each, nothing in chat");
}

#[test]
fn no_probe_in_cities_or_inns_and_the_clients_kill_switch_or_the_setting_stops_probes_and_answers() {
	let out = probe(
		r#"
		local out = {}
		w.resting = true
		meet("target")
		out.resting = #whispers()
		w.resting = false
		stub.advance(31)
		meet("target")
		out.away = #whispers()
		-- Polestar Client's kill switch: no probes, no answers, the events gone.
		HopHopQuestClientInfo = { latest = "0.3.6", checked = time(), releases = { "0.3.6" }, probe = false }
		U.Listen()
		stub.advance(31)
		meet("target")
		hear("Bob Stone-TestRealm", "PSV2?22")
		stub.advance(3)
		out.kill = { sent = #whispers(), probing = U.Probing() }
		HopHopQuestClientInfo = nil
		U.Listen()
		-- The setting.
		HopHopQuest.Set("update.probe", false)
		stub.advance(31)
		meet("target")
		hear("Cy Hill-TestRealm", "PSV2?22")
		stub.advance(3)
		out.setting = { sent = #whispers(), probing = U.Probing() }
		HopHopQuest.Set("update.probe", true)
		out.back = U.Probing()
		emit(out)"#,
	);
	assert_eq!(
		out[0],
		json!({ "resting": 0, "away": 1, "kill": { "sent": 0, "probing": false }, "setting": { "sent": 0, "probing": false }, "back": true }),
		"a rest area (IsResting) skips; ClientInfo's probe = false and update.probe off send and answer nothing, the events unregistered"
	);
}

#[test]
fn at_most_20_probes_are_answered_a_session() {
	let out = probe(
		r#"
		for i = 1, 25 do hear("Pl" .. i .. " Stone-TestRealm", "PSV2?22") end
		stub.advance(3)
		emit({ answers = #whispers() })"#,
	);
	assert_eq!(out[0], json!({ "answers": 20 }));
}

// 1,000 mouseovers while a probe waits out PROBE_GAP, then 1,000 at the session's limit, through the game's
// event dispatch with Core's init, Compat and Update.lua alone (Engine and Names have mouseover handlers of their
// own): no work past the first comparison, no allocation, and at the limit the events are unregistered.
#[test]
fn a_thousand_mouseovers_at_the_limit_cost_one_comparison_each_and_allocate_nothing() {
	let out = emitted(&RunAddon {
		stubs: vec!["stub_world.lua", "stub_party.lua"],
		before: META.into(),
		addons: vec![Addon::files("HopHopQuest", &["Core/Init.lua", "Core/Compat.lua", "Core/Update.lua"])],
		// Party.lua (and its defaults) isn't loaded: sharing is on as saved.
		saved: vec![("HopHopQuest".to_string(), "HopHopQuestDB = { schema = 1, settings = { party = { share = true } } }".to_string())],
		login: true,
		script: format!(
			"{PROBE_HEAD}\n{}",
			r#"
		local frame
		for _, f in ipairs(stub.frames) do if f.events and f.events.UPDATE_MOUSEOVER_UNIT then frame = f end end
		meet("mouseover")           -- the probe goes out: the next ones wait PROBE_GAP
		local first = #whispers()
		local work = 0
		local probeTarget, unitName = U.ProbeTarget, UnitName
		U.ProbeTarget = function(...) work = work + 1 return probeTarget(...) end
		UnitName = function(...) work = work + 1 return unitName(...) end
		local onEvent = frame.scripts.OnEvent
		for i = 1, 20 do onEvent(frame, "UPDATE_MOUSEOVER_UNIT") end
		local gap = stub.leftBy(function() onEvent(frame, "UPDATE_MOUSEOVER_UNIT") end, 1000)
		local inGap = work
		-- At the session's limit: the events are gone, so a mouseover reaches nothing of HopHopQuest's.
		U.PROBE_SESSION = 1
		U.Listen()
		local limit = stub.leftBy(function() onEvent(frame, "UPDATE_MOUSEOVER_UNIT") end, 1000)
		emit({ first = first, gap = gap, limit = limit, inGap = inGap, atLimit = work - inGap, probing = U.Probing() })"#
		),
	});
	let o = &out[0];
	assert_eq!(o["first"], 1);
	assert_eq!((o["inGap"].as_i64(), o["atLimit"].as_i64(), o["probing"].as_bool()), (Some(0), Some(0), Some(false)), "{o}");
	let (gap, limit) = (o["gap"].as_f64().unwrap(), o["limit"].as_f64().unwrap());
	assert!(gap < 0.5 && limit < 0.5, "1,000 mouseovers allocated {gap:.2} KiB in the gap and {limit:.2} KiB at the limit");
}
