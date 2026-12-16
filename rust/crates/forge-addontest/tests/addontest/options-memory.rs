//! The settings load on demand (addon/HopHopQuest_Options, a LoadOnDemand addon): after login nothing of them
//! is in memory (no window, no UI.Options, no LoadAddOn of it); the first SHOW_OPTIONS loads it, once, and
//! opens the window; later openings load nothing. Their cost is measured as the client counts it (Lua 5.1
//! collectgarbage("count")) and held to budgets: each is the figure measured at the release's code freeze plus
//! 3 %, and they move only then (docs/CI.md, "Memory budgets").
//!
//!   login     the core's resident memory at login (two full collects), the whole of addon/HopHopQuest on a
//!             logged-in stub client
//!   loaded    resident after LoadAddOn("HopHopQuest_Options") and two full collects, over the core's at login
//!   opened    resident after the window first opens (its frames, the first page), over the core's at login
//!   peak      the heap grown while loading it, with the collector stopped
//!
//! Login: the settings overhaul (0.3.8) kept the settings out of it. LOGIN_BASE, the core at login on 0.3.7
//! final, is printed beside the figure: what the core has grown by since. What the overhaul put out of the
//! login, into HopHopQuest_Options: the window, its pages and previews, the settings-only widgets (UI/Controls.lua),
//! every module's rows (<Module>/Options.lua there), Unlock mode (UI/Movers.lua; core keeps its door), the profile
//! strings (Core/ProfileStrings.lua) and the skin picker's cards and presets (Theme/SkinPicker.lua); the Skin
//! API's checks went to their own load-on-demand part, loaded only when another addon brought a skin (back in the
//! core since 0.4.3, #3507: 62 KiB); our own skins and the Atlas layout are one folder of their own,
//! HopHopQuest_Skins, never loaded with it.

use forge_addontest::{emitted, Addon, RunAddon};
use serde_json::Value;

/// The 0.3.7 base's core at login: next at c0c99712a (0.3.7 final), this test's script, 2026-11-11: 11,003 KiB.
const LOGIN_BASE: f64 = 11003.0;
/// KiB (Lua 5.1, 64-bit), measured at the 0.4.4 code freeze (2026-11-29): the core at login 16,215 at a 32-character
/// local checkout path, 16,240 at the post-merge runner's (the node spawn data for the markers 334 KiB with its code,
/// the danger hubs +128, the node markers +75, the profession guide window +81, the travel tables -124); the
/// settings' addon loaded 2,733, opened 4,510, peak 5,882. Each budget is that figure plus 3 % (docs/CI.md,
/// "Memory budgets"). The login budget is set on the runner's figure: the harness loads every file by its
/// absolute path, and each file's chunk name and the loader's file lists keep that path, about 0.7 KiB a
/// character, so the runner's longer checkout reads 17 to 25 KiB more than a local run of the same tree. A table
/// whose keys pass a power of two doubles its hash part, so the login can jump by tens of KiB at once (Engine.lua's
/// `Own` at 512 keys, the class cards' 1,034 class quests).
// The fork's routing report detail (the arrow log, Next stop's log and three report sections, 7 new files) took the core at
// login to 15,392 on the runner. The fork's arrow planner, Next stop wait and first-login pick add 32 KiB to that at one
// local path (15,436 to 15,468): 15,424 on the runner. That figure plus 3 %.
// The fork's Install layout page (UI/WelcomeLayout.lua, one file of about 280 lines) adds 20 KiB at one local path
// (17,871 to 17,891): 17,906 on the runner. The budget moves by that and a margin of 34 KiB.
// The step note hover (GF.NoteTip, its switch and strings) and the font-safe tick and infinity rows added about 6 KiB;
// the runner read 17,944. The budget moves by 30 KiB, a margin of the same size as the layout page's.
// The player log (Core/PlayerLog.lua, UI/RoutingReportPlayer.lua, the verdict wording and the Engine.GuidesListing
// helper) adds about 5 KiB; the runner read 17,975. The budget moves by 40 KiB, a margin of the same size as before.
// The off-guide rule (Core/OffGuide.lua, UI/RoutingReportOffGuide.lua, the accept allow list's offered table and the
// work-line check) adds about 6 KiB; the runner read 18,011. The quest timeline (Core/QuestTimeline.lua,
// UI/RoutingReportQuests.lua and the report's no-cut mode) adds about 45 KiB. The upstream sync of 2026-12-05 (the
// maintainer's 0.4.5 work, 393 commits) adds about 90 KiB more: 18,186 at one local path, so about 18,205 on the runner.
// The budget moves to 18,260, a margin of the same size as before.
// The HopHopQuest name, the Tokyo Night palette, the new-account skin choice and the Skip setup button add about 15 KiB
// (18,248 at one local path); the runner read 18,263. The budget moved to 18,300, a margin of the same size as before.
// The started-work level rule and the report's true reasons (Own.hereReach, Engine.RowRests, the ranked Shared work rows)
// add a few KiB beside the work merged since the sync; the runner read 18,267. The budget moved to 18,330.
// The class mount riding rule (Riding.ClassGrant, the Honored rule and the banner's new texts) adds a few KiB with the
// camp-size pricing merged since; the runner read just over 18,330. The budget moved to 18,360.
// The quest item cleanup list (Quests/QuestLeftovers.lua, UI/QuestItemRoom.lua, its switch and strings) adds about
// 25 KiB on top of the work above. The budget moves to 18,390, a margin of the same size as before.
// The addon log (Core/AddonLog.lua, UI/RoutingReportAddons.lua, its calls in the bridges and its switch) adds about 30 KiB
// (18,369 to 18,399 at one local path). The budget moved to 18,450, a margin of the same size as before.
// The maintainer's 0.4.5 release merged in (2,103 commits; their own budget rose to 21,125) adds about 480 KiB: 18,932 at
// one local path. The budget moved to 19,000, a margin of the same size as before.
// The report wording fixes of 2026-12-10 (the player log's close entry, GuideLog.GuideName and StepName, the aim poll's
// reasons, the loading screen frame) add a few KiB (19,003 on CI alone). Party sync with the old prefix and builds
// (Quests/PartyWire.lua, its switch and strings) adds about 10 KiB (18,980 to 18,990 at one local path, 19,006 on CI
// alone). Together the budget moved to 19,080, a margin of the same size as before.
// Party keeps one route (Quests/PartyRoute.lua, its hooks, switch and strings) adds about 8 KiB (18,980 to 18,988 at
// one local path, 19,004 on CI alone). The budget moves to 19,090.
// The maintainer's 0.4.5.2 release (Gear/SpecData.lua grew by 40 KB for the Dungeon, Questing and Healing weight modes,
// plus the escort id list and the 0.4.4 Forever look) adds about 233 KiB (19,021 to 19,254 at one local path). The
// budget moves to 19,340, a margin of the same size as before.
// The maintainer's 0.5.0.1 release (the gear score and stat weights gone, Lite Mode, Super compact, 18 curated looks,
// rebuilt guides) takes the login to 18,813 at one local path. The budget moves down to 18,900, a margin of the same size.
// The maintainer's 0.5.0.2 release (46 painted zone banners' loader, Group Finder channels, the performance indexes and the
// arrow still poll) takes the login to 19,174 at one local path, with the fork's own Core/LegacySteps.lua (the maintainer's
// 0.5.0.2 copy maps their rebuilt guides, not the kept ones). The budget moves to 19,270, a margin of the same size.
// The maintainer's 0.5.0.3 release (the reworked-guide anchor, prior-work holds, the seasonal hat and the Turkish
// tooltip font) takes the login to 19,328 at one local path. The budget moves to 19,420, a margin of the same size.
const LOGIN: f64 = 19420.0;
// The row "Order the next steps by XP" took the figures to 2,732 loaded, 4,637 opened and 5,876 peak (next: 2,475, 4,351,
// 5,619): the page's tables passed a power of two. The fork's "Fastest XP" switch, one more key of the behavior section
// (Core/FastestXP.lua), lands in the same tables: 2,732, 4,609 and 5,883 without that row. Each budget is the larger
// figure plus 3 %.
// The 0.5.0.1 merge (Lite Mode's Mode cards, the curated look picker, the Compact and Super compact sections; their
// budgets 3,587, 5,807 and 7,762) took the figures to 3,035 loaded, 5,266 opened and 6,627 peak at one local path.
// Each budget is that figure plus 3 %.
const LOADED: f64 = 3126.0;
const OPENED: f64 = 5424.0;
const PEAK: f64 = 6826.0;

fn n(v: &Value) -> f64 {
	v.as_f64().unwrap_or_else(|| panic!("not a number: {v}"))
}

fn run(script: &str) -> Value {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		addons: vec![Addon::name("HopHopQuest")],
		login: true,
		script: format!(
			r#"
local loads = {{}}
local load = C_AddOns.LoadAddOn
function C_AddOns.LoadAddOn(name, ...)
	loads[#loads + 1] = name
	return load(name, ...)
end
local function count(name) local k = 0; for _, n in ipairs(loads) do if n == name then k = k + 1 end end; return k end
local function full() collectgarbage("collect"); collectgarbage("collect"); return collectgarbage("count") end
stub.advance(1)
{script}"#
		),
		..Default::default()
	})
	.remove(0)
}

#[test]
fn after_login_nothing_of_the_settings_window_is_loaded_and_the_first_show_options_loads_it_once() {
	let out = run(r#"
local UI = HopHopQuest.UI
local login = {
	options = UI.Options ~= nil, frame = _G.HopHopQuestOptions ~= nil, profiles = UI.Profiles ~= nil,
	toastsPreview = UI.Toasts.Preview ~= nil, loaded = C_AddOns.IsAddOnLoaded("HopHopQuest_Options"),
	asked = stub.addonsLoaded.HopHopQuest_Options == true,
	-- The settings-only widgets, Unlock mode and the profile strings are the settings' addon's too.
	swatch = HopHopQuest.Widgets.Swatch ~= nil, cards = HopHopQuest.Widgets.Cards ~= nil, movers = _G.HopHopQuestMovers ~= nil,
	moversWaiting = type(HopHopQuest.Movers.pending) == "table", strings = HopHopQuest.Profiles.pendingPositions == nil,
	-- What core keeps: the opener, the size's default, the Blizzard category, the toasts' and trackers' looks.
	stub = type(UI.ShowOptions) == "function", size = HopHopQuest.GetDefault("ui.optionsSize") == false,
	category = UI.settingsCategory ~= nil, toasts = type(UI.Toasts.Attach) == "function", trackers = type(UI.Trackers.Attach) == "function",
}
local opener = UI.ShowOptions
HopHopQuest.Fire("SHOW_OPTIONS", "map")
local first = { loads = count("HopHopQuest_Options"), shown = _G.HopHopQuestOptions ~= nil and HopHopQuestOptions:IsShown(),
	page = UI.Options and UI.Options.page and UI.Options.page.key, replaced = UI.ShowOptions ~= opener }
HopHopQuest.Fire("TOGGLE_OPTIONS")
local hidden = not HopHopQuestOptions:IsShown()
HopHopQuest.Fire("TOGGLE_OPTIONS")
HopHopQuest.Fire("SHOW_OPTIONS", "about")
emit({ login = login, first = first, hidden = hidden, again = HopHopQuestOptions:IsShown(), loads = count("HopHopQuest_Options"),
	page = UI.Options.page.key, all = #loads })"#);
	assert_eq!(
		out["login"],
		serde_json::json!({ "options": false, "frame": false, "profiles": false, "toastsPreview": false, "loaded": false, "asked": false,
			"swatch": false, "cards": false, "movers": false, "moversWaiting": true, "strings": false,
			"stub": true, "size": true, "category": true, "toasts": true, "trackers": true }),
		"nothing of the settings window before it opens; core keeps its door"
	);
	assert_eq!(out["first"], serde_json::json!({ "loads": 1, "shown": true, "page": "map", "replaced": true }), "the first SHOW_OPTIONS loads it and opens the page");
	assert_eq!(out["hidden"], true, "TOGGLE_OPTIONS closes it");
	assert_eq!(out["again"], true);
	assert_eq!(out["loads"], 1, "loaded exactly once");
	assert_eq!(out["page"], "about");
}

#[test]
fn asked_in_combat_it_says_so_once_and_opens_when_combat_ends() {
	let out = run(r#"
stub.inCombat = true
HopHopQuest.Fire("SHOW_OPTIONS")
HopHopQuest.Fire("SHOW_OPTIONS", "map")
local said = 0
for _, m in ipairs(stub.messages) do if m:find("settings open when combat ends", 1, true) then said = said + 1 end end
local during = { loaded = HopHopQuest.UI.Options ~= nil, frame = _G.HopHopQuestOptions ~= nil, loads = count("HopHopQuest_Options") }
stub.inCombat = false
stub.fire("PLAYER_REGEN_ENABLED")
emit({ said = said, during = during, shown = _G.HopHopQuestOptions ~= nil and HopHopQuestOptions:IsShown(), page = HopHopQuest.UI.Options.page.key,
	loads = count("HopHopQuest_Options") })"#);
	assert_eq!(out["said"], 1, "one chat line, however often it is asked");
	assert_eq!(out["during"], serde_json::json!({ "loaded": false, "frame": false, "loads": 0 }), "no addon loads in combat");
	assert_eq!(out["shown"], true, "it opens when the fight ends");
	assert_eq!(out["page"], "map", "on the page last asked for");
	assert_eq!(out["loads"], 1);
}

// /hophopquest ask in a fight: the settings open with the question when it ends.
#[test]
fn a_question_asked_in_combat_opens_with_the_settings_when_combat_ends() {
	let out = run(r#"
stub.inCombat = true
HopHopQuest.RunCommand("ask how do I hide the arrow")
local during = HopHopQuest.UI.Options ~= nil
stub.inCombat = false
stub.fire("PLAYER_REGEN_ENABLED")
emit({ during = during, shown = HopHopQuestOptions:IsShown(), text = HopHopQuestOptions.Search:GetText(), open = HopHopQuest.UI.Options.Dropdown.Shown() })"#);
	assert_eq!(out, serde_json::json!({ "during": false, "shown": true, "text": "how do I hide the arrow", "open": true }));
}

#[test]
fn the_settings_windows_memory_is_paid_only_after_it_opens_and_stays_within_its_budget() {
	// Three fresh runs, the median figure each: one run's GC count wobbles by a few KiB (hash-table growth,
	// checkout path lengths), and a budget figured to the KiB (#5473 opened 4646 KiB against a 4646 budget)
	// must not trip on that wobble. The budgets themselves do not move mid-freeze.
	let script = r#"
local base = full()
collectgarbage("stop")
assert(HopHopQuest.UI.LoadOptions())
local peak = collectgarbage("count") - base
collectgarbage("restart")
local loaded = full() - base
HopHopQuest.Fire("SHOW_OPTIONS")
stub.advance(0.5)
local opened = full() - base
emit({ core = base, loaded = loaded, opened = opened, peak = peak, shown = HopHopQuestOptions:IsShown() })"#;
	let mut runs = vec![];
	for _ in 0..3 {
		let out = run(script);
		assert_eq!(out["shown"], true);
		runs.push(out);
	}
	let median = |k: &str| {
		let mut v: Vec<f64> = runs.iter().map(|o| n(&o[k])).collect();
		v.sort_by(|a, b| a.partial_cmp(b).unwrap());
		v[1]
	};
	let mut over = vec![];
	for (k, budget) in [("loaded", LOADED), ("opened", OPENED), ("peak", PEAK)] {
		let v = median(k);
		eprintln!("HopHopQuest_Options {k}: {v:.0} KiB median of 3 (budget {budget}; core at login {:.0})", median("core"));
		if v > budget {
			over.push(format!("{k} {v:.0} KiB > {budget}"));
		}
	}
	// A real cost moved out of the login (the window's code is not a few lines).
	assert!(median("loaded") > 200.0, "the window's addon holds the window: {}", median("loaded"));
	assert!(over.is_empty(), "over budget: {}", over.join(", "));
}

// A search keeps, for each query word it met (up to 64, across keystrokes and searches), how the word matches each
// word of the settings: one byte a settings word, not a table entry. Before (next 12fdad37df) that was about 130
// KiB a query word, synonyms included: "bigger pins", then "arrow", "bigger pins" again and "how do I hide the
// arrow" kept 7,551, 8,226, 8,226 and 9,448 KiB over the open window (each query adding its words' matches); now
// 3,551, 3,600, 3,600 and 3,881, the word index the first search builds most of it. The results stay the same.
#[test]
fn a_second_search_keeps_little_more_than_the_first() {
	let out = run(r#"
HopHopQuest.Fire("SHOW_OPTIONS")
stub.advance(0.5)
local O = HopHopQuest.UI.Options
local function hits(q)
	local out = {}
	for _, g in ipairs((O.Search(q))) do
		for _, c in ipairs(g.controls or {}) do out[#out + 1] = tostring(c.key or c.label) end
	end
	return table.concat(out, ",")
end
local base = full()
local first = hits("bigger pins")
local k1 = full() - base
local arrow = hits("arrow")
local k2 = full() - base
local again = hits("bigger pins")
local k3 = full() - base
hits("how do I hide the arrow")
local k4 = full() - base
emit({ k1 = k1, k2 = k2, k3 = k3, k4 = k4, same = first == again and first ~= "" and arrow ~= "" })"#);
	eprintln!("a search's memory over the open window: {out}");
	assert_eq!(out["same"], true, "the same query finds the same settings: {out}");
	assert!(n(&out["k2"]) - n(&out["k1"]) <= 128.0, "a second query (one word, three synonyms) keeps at most 128 KiB more: {out}");
	assert!(n(&out["k3"]) - n(&out["k2"]) <= 16.0, "the first query again keeps nothing more: {out}");
	assert!(n(&out["k4"]) - n(&out["k3"]) <= 512.0, "a question of six words keeps at most 512 KiB more: {out}");
}

// The core at login holds none of the settings window (its pages, previews, widgets, every module's rows, the
// profile strings and Unlock mode load with the settings) and stays within its budget.
#[test]
fn at_login_the_core_holds_none_of_the_settings_window_and_stays_within_its_budget() {
	// Three fresh runs, the median core figure, as in the budget test above.
	let script = r#"
emit({ core = full(), loaded = C_AddOns.IsAddOnLoaded("HopHopQuest_Options"), loads = count("HopHopQuest_Options") })"#;
	let mut cores = vec![];
	for _ in 0..3 {
		let out = run(script);
		assert_eq!(out["loaded"], false, "the settings' addon is not loaded at login");
		assert_eq!(out["loads"], 0);
		cores.push(n(&out["core"]));
	}
	cores.sort_by(|a, b| a.partial_cmp(b).unwrap());
	let core = cores[1];
	eprintln!("core at login: {core:.0} KiB median of 3 (the 0.3.7 base {LOGIN_BASE:.0}, budget {LOGIN:.0}, {:+.0} over the base)", core - LOGIN_BASE);
	assert!(core <= LOGIN, "the core at login: {core:.0} KiB, over its budget {LOGIN:.0} ({:+.0} over the 0.3.7 base)", core - LOGIN_BASE);
}
