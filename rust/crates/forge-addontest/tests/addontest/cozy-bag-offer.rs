//! The Cozy Sleeping Bag offer (addon/HopHopQuest/UI/CozyBagOffer.lua, fork switch fork.cozyBag): one card that
//! recommends the quest chain to a Horde character at level 27, asks again at 30, 33 and 36 after Ask me later, and
//! stops after Never ask me again or Start the chain. Over the real UI modules with the fake Engine of stub_ui.lua.

use forge_addontest::{emitted, Addon, RunAddon};
use serde_json::{json, Value};

const FILES: [&str; 3] = ["Core/Core.xml", "Theme/Theme.xml", "UI/UI.xml"];

// The pack the chain guide lives in, as the shipped Guides pack registers itself.
const PACK: &str = r#"HopHopQuest.RegisterPack({ addon = "HopHopQuest_Guides", id = "guides", format = 1, title = "Guides", author = "HopHopQuest", version = "1", license = "MIT" })"#;

const SETUP: &str = r#"uistub.player.level, uistub.player.race, uistub.player.class, uistub.player.faction = 20, "Orc", "WARRIOR", "Horde"
UnitFactionGroup = function() return "Horde", "Horde" end
local done, log, bag = {}, {}, { n = 0 }
HopHopQuest.Compat.IsQuestCompleted = function(id) return done[id] or false end
HopHopQuest.Compat.IsOnQuest = function(id) return log[id] or false end
HopHopQuest.Compat.GetItemCount = function(id) if id == 211527 then return bag.n end return 0 end
HopHopQuest.RegisterGuide({ id = "forever/miscellaneous/cozy-sleeping-bag", pack = "guides", title = "Cozy Sleeping Bag", minLevel = 14, maxLevel = 32,
	steps = { { title = "The note", goals = { { t = "goto", map = 1413, x = 46.3, y = 73.9, text = "Remains" } } } } })
local CT, CB = HopHopQuest.UI.ClassToast, HopHopQuest.UI.CozyBagOffer
CT.Check = function() return false end -- the class quest card stays out of these
local function card()
	local f = CT.frame
	if not (f and f:IsShown()) then return { shown = false } end
	return { shown = true, kind = CT.current and CT.current.kind, title = f.Title:GetText(), route = f.Route:IsShown() and f.Route:GetText() or false,
		act = f.Act:IsShown() and f.Act.Label:GetText() or false, off = f.Off:IsShown() and f.Off.Label:GetText() or false,
		later = f.Later:IsShown() and f.Later.Label:GetText() or false }
end
local function levelUp(level)
	uistub.player.level = level
	stub.fire("PLAYER_LEVEL_UP", level)
	stub.advance(CB.DELAY + 2)
end
local function mine() return HopHopQuest.CharState().cozyBag or {} end
-- The fake Engine and guide list know only their sample guides: let them find the registered chain guide too.
setmetatable(uistub.guides, { __index = function(_, k) return uistub.realGuides.Get(k) end })
local function realOpen() uistub.openTabs({ { uistub.elwynn, 1 } }, 1) end
"#;

fn run(script: &str) -> Vec<Value> {
	emitted(&RunAddon {
		stubs: vec!["stub_ui.lua"],
		before: String::new(),
		addons: vec![Addon::files("HopHopQuest", &FILES)],
		script: format!("uistub.install()\nstub.login()\n{PACK}\n{SETUP}\n{script}"),
		..Default::default()
	})
}

#[test]
fn a_horde_character_gets_the_card_at_27_and_not_before() {
	let out = run(r#"
		levelUp(26)
		emit({ early = card().shown, due = CB.Due(26) or false })
		levelUp(27)
		emit(card())"#);
	assert_eq!(out[0], json!({ "early": false, "due": false }));
	assert_eq!(
		out[1],
		json!({
			"shown": true,
			"kind": "cozybag",
			"title": "Get the Cozy Sleeping Bag",
			"route": "The chain takes about 40 minutes and pays 10,950 XP. Rest in the bag for 3 minutes every 2 hours, best while you would wait anyway.",
			"act": "Start the chain",
			"off": "Never ask me again",
			"later": "Ask me later",
		})
	);
}

#[test]
fn an_alliance_character_gets_no_card_because_its_trip_is_not_measured() {
	let out = run(r#"
		uistub.player.faction = "Alliance"
		UnitFactionGroup = function() return "Alliance", "Alliance" end
		levelUp(27)
		emit({ shown = card().shown, due = CB.Due(27) or false })"#);
	assert_eq!(out[0], json!({ "shown": false, "due": false }));
}

#[test]
fn ask_me_later_asks_again_at_30_33_and_36_and_the_last_card_closes() {
	let out = run(r#"
		levelUp(27)
		CT.frame.Later:Click()
		levelUp(29)
		local a = card().shown
		levelUp(30)
		local b = card()
		CT.frame.Later:Click()
		levelUp(33)
		CT.frame.Later:Click()
		levelUp(36)
		local d = card()
		CT.frame.Later:Click()
		levelUp(37)
		emit({ between = a, at30 = b.shown, route30 = b.route, at36 = d.later, after = card().shown, due = CB.Due(40) or false, asked = mine().asked })"#);
	assert_eq!(
		out[0],
		json!({
			"between": false,
			"at30": true,
			"route30": "The trip costs more now than at level 27, and the older quests pay half. The bag still gives 3% XP for the rest of your leveling.",
			"at36": "Close",
			"after": false,
			"due": false,
			"asked": 4,
		})
	);
}

#[test]
fn a_character_first_seen_at_35_is_asked_once_for_the_ask_it_has_reached() {
	let out = run(r#"
		levelUp(35)
		local c = card()
		CT.frame.Later:Click()
		levelUp(36)
		emit({ first = c.shown, later = c.later, asked = mine().asked, next = card().later })"#);
	assert_eq!(out[0], json!({ "first": true, "later": "Ask me later", "asked": 4, "next": "Close" }));
}

#[test]
fn never_ask_me_again_keeps_the_card_away_for_good() {
	let out = run(r#"
		levelUp(27)
		CT.frame.Off:Click()
		levelUp(30)
		emit({ answer = mine().answer, shown = card().shown, due = CB.Due(33) or false })"#);
	assert_eq!(out[0], json!({ "answer": "never", "shown": false, "due": false }));
}

#[test]
fn start_the_chain_opens_its_guide_and_the_card_never_comes_back() {
	let out = run(r#"
		realOpen()
		levelUp(27)
		CT.frame.Act:Click()
		levelUp(30)
		emit({ active = HopHopQuest.Engine.GetGuide().id, answer = mine().answer, shown = card().shown, due = CB.Due(33) or false })"#);
	assert_eq!(out[0], json!({ "active": "forever/miscellaneous/cozy-sleeping-bag", "answer": "run", "shown": false, "due": false }));
}

#[test]
fn a_character_that_owns_the_bag_or_took_a_chain_quest_is_not_asked() {
	let out = run(r#"
		bag.n = 1
		levelUp(27)
		local owns = { shown = card().shown, answer = mine().answer }
		bag.n = 0
		done[79192] = true
		levelUp(30)
		emit({ owns = owns, quest = { shown = card().shown, answer = mine().answer } })"#);
	assert_eq!(out[0]["owns"], json!({ "shown": false, "answer": "started" }));
	assert_eq!(out[0]["quest"], json!({ "shown": false, "answer": "started" }));
}

#[test]
fn a_taken_chain_quest_in_the_log_stops_the_card() {
	let out = run(r#"
		log[79007] = true
		levelUp(27)
		emit({ shown = card().shown, answer = mine().answer })"#);
	assert_eq!(out[0], json!({ "shown": false, "answer": "started" }));
}

#[test]
fn hardcore_and_the_switch_off_keep_the_card_away() {
	let out = run(r#"
		C_GameRules = { IsHardcoreActive = function() return true end }
		levelUp(27)
		local hardcore = card().shown
		C_GameRules = nil
		HopHopQuest.Set("fork.cozyBag", false)
		levelUp(30)
		emit({ hardcore = hardcore, off = card().shown, due = CB.Due(30) or false })"#);
	assert_eq!(out[0], json!({ "hardcore": false, "off": false, "due": false }));
}

#[test]
fn the_card_waits_while_another_card_is_up_and_shows_when_it_is_free() {
	let out = run(r#"
		CT.ShowCard({ kind = "other", title = "Other card", head = "X", facts = "X", icon = HopHopQuest.Theme.Media("icon-collect"), iconColor = "accent", act = { label = "Go", run = function() end } })
		levelUp(27)
		local waiting = card().kind
		CT.Hide()
		stub.advance(HopHopQuest.Busy.RETRY + 1)
		emit({ waiting = waiting, after = card().kind })"#);
	assert_eq!(out[0], json!({ "waiting": "other", "after": "cozybag" }));
}
