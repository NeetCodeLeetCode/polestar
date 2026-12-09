//! The dungeon offer (addon/HopHopQuest/UI/DungeonOffer.lua, fork switch fork.dungeonOffer): the dungeon heads-up card
//! keeps one answer for each dungeon (Pick up the quests: Run, Not this one: Skip, Ask me later: once more), Install's
//! Groups page asks whether to offer dungeons at all, and a pick-up guide closed halfway says how many quests are left.
//! Over the Dungeons runtime and the synthetic Codex pack of ui-dungeons.rs (Wailing Caverns, 17-24, best at 19), for
//! a level 20 Tauren.

use crate::ui_dungeons::pack;
use forge_addontest::{emitted, Addon, RunAddon};
use serde_json::{json, Value};

const FILES: [&str; 6] = ["Core/Core.xml", "Theme/Theme.xml", "Gear/Gear.xml", "Lookup/Lookup.xml", "Dungeons/Dungeons.xml", "UI/UI.xml"];

const SETUP: &str = r#"uistub.player.level, uistub.player.race, uistub.player.class, uistub.player.faction = 20, "Tauren", "DRUID", "Horde"
UnitFactionGroup = function() return "Horde", "Horde" end
local done, log = { [1490] = true }, { [914] = true }
HopHopQuest.Compat.IsQuestCompleted = function(id) return done[id] or false end
HopHopQuest.Compat.IsOnQuest = function(id) return log[id] or false end
HopHopQuest.Compat.IsQuestReadyForTurnIn = function() return false end
local DT, CT, DO = HopHopQuest.UI.DungeonToast, HopHopQuest.UI.ClassToast, HopHopQuest.UI.DungeonOffer
CT.Check = function() return false end -- the Druid's own class quest card stays out of these
local KEY = "wailing-caverns"
local MAP = HopHopQuest.Dungeons.Get(KEY).map
local function card()
	local f = CT.frame
	if not (f and f:IsShown()) then return { shown = false } end
	return { shown = true, dungeon = CT.current and CT.current.dungeon, title = f.Title:GetText(), route = f.Route:IsShown() and f.Route:GetText() or false,
		act = f.Act:IsShown() and f.Act.Label:GetText() or false, more = f.More:IsShown() and f.More.Label:GetText() or false,
		off = f.Off:IsShown() and f.Off.Label:GetText() or false, later = f.Later:IsShown() and f.Later.Label:GetText() or false }
end
local function levelUp(level)
	uistub.player.level = level
	stub.fire("PLAYER_LEVEL_UP", level)
	stub.advance(2)
end
local function answer() local a = HopHopQuest.CharState().dungeons[MAP] if a == nil then return "none" end return a end
local function offer() return (HopHopQuest.CharState().dungeonOffer or {})[KEY] or false end
local function due(level) return #DT.Candidates(level, "levelup") end
-- The fake Engine opens only its sample guides: let it open the registered pick-up guide too.
local function realPickUp()
	setmetatable(uistub.guides, { __index = function(_, k) return uistub.realGuides.Get(k) end })
	uistub.openTabs({ { uistub.elwynn, 1 } }, 1)
end
"#;

fn run(script: &str) -> Vec<Value> {
	let p = pack();
	emitted(&RunAddon {
		stubs: vec!["stub_ui.lua"],
		before: p.stub_lua.clone(),
		addons: vec![Addon::files("HopHopQuest", &FILES)],
		script: format!("uistub.install()\nstub.login()\n{SETUP}\n{script}"),
		..Default::default()
	})
}

#[test]
fn the_card_asks_with_its_three_answers_and_not_this_one_saves_skip_for_good() {
	let out = run(r#"
		levelUp(20)
		emit(card())
		CT.frame.More:Click()
		emit({ card = card().shown, answer = answer(), due = due(21) })
		levelUp(21)
		emit({ again = card().shown })"#);
	assert_eq!(
		out[0],
		json!({
			"shown": true,
			"dungeon": "wailing-caverns",
			"title": "Wailing Caverns is open to you",
			"route": "A quest guide picks them up on a short route and ends at the door.",
			"act": "Pick up the quests",
			"more": "Not this one",
			"off": "No more dungeon offers",
			"later": "Ask me later",
		})
	);
	assert_eq!(out[1], json!({ "card": false, "answer": false, "due": 0 }), "Skip is the route's own answer for the dungeon");
	assert_eq!(out[2], json!({ "again": false }));
}

#[test]
fn ask_me_later_brings_the_card_back_once_with_close_and_closing_it_then_saves_skip() {
	let out = run(r#"
		levelUp(20)
		CT.frame.Later:Click()
		emit({ answer = answer(), offer = offer() })
		levelUp(21)
		local c = card()
		emit({ back = c.shown, later = c.later, more = c.more })
		CT.frame.Later:Click()
		emit({ answer = answer(), offer = offer(), due = due(22) })"#);
	assert_eq!(out[0], json!({ "answer": "none", "offer": "later" }), "no answer yet");
	assert_eq!(out[1], json!({ "back": true, "later": "Close", "more": "Not this one" }), "back once, at the next level-up");
	assert_eq!(out[2], json!({ "answer": false, "offer": false, "due": 0 }), "asked twice at most");
}

#[test]
fn the_close_button_on_the_first_card_is_ask_me_later() {
	let out = run(r#"
		levelUp(20)
		CT.frame.Close:Click()
		emit({ answer = answer(), offer = offer(), due = due(21) })"#);
	assert_eq!(out[0], json!({ "answer": "none", "offer": "later", "due": 1 }));
}

#[test]
fn pick_up_the_quests_saves_run_and_the_card_is_not_asked_again() {
	let out = run(r#"
		realPickUp()
		levelUp(20)
		CT.frame.Act:Click()
		emit({ active = HopHopQuest.Engine.GetGuide().id, answer = answer(), due = due(21) })"#);
	assert_eq!(out[0], json!({ "active": "lookup/pickup/wailing-caverns", "answer": true, "due": 0 }));
}

#[test]
fn no_more_dungeon_offers_turns_the_cards_off() {
	let out = run(r#"
		levelUp(20)
		CT.frame.Off:Click()
		emit({ setting = HopHopQuest.Get("dungeons.headsUp"), answer = answer(), due = due(21) })"#);
	assert_eq!(out[0], json!({ "setting": false, "answer": "none", "due": 0 }));
}

#[test]
fn with_the_switch_off_the_card_is_the_maintainers() {
	let out = run(r#"
		HopHopQuest.Set("fork.dungeonOffer", false)
		levelUp(20)
		local c = card()
		CT.frame.Later:Click()
		emit({ more = c.more, off = c.off, later = c.later, route = c.route, answer = answer(), offer = offer() })"#);
	assert_eq!(out[0], json!({ "more": "Open in Dungeons", "off": "Turn these off", "later": "Later", "route": false, "answer": "none", "offer": false }));
}

// The pick-up guide closed with one of its quests in the log and others still to take: the guide window's notice of
// the closed tab says how many, and stays past the banner's 10 seconds. Once for each dungeon.
#[test]
fn a_pick_up_guide_closed_halfway_says_how_many_quests_are_left_once() {
	let out = run(r#"
		realPickUp()
		DT.PickUp(KEY)
		local have, left = DO.Halfway(KEY)
		local GF = HopHopQuest.UI.GuideFrame
		HopHopQuest.Fire("TAB_CLOSED", "lookup/pickup/" .. KEY)
		stub.advance(12)
		local n = GF.notices and GF.notices.closedTab
		emit({ have = have, left = left, title = n and n.title or false })
		GF.notices.closedTab = nil
		HopHopQuest.Fire("TAB_CLOSED", "lookup/pickup/" .. KEY)
		stub.advance(12)
		emit({ second = GF.notices.closedTab ~= nil })"#);
	let (have, left) = (out[0]["have"].as_i64().unwrap(), out[0]["left"].as_i64().unwrap());
	assert!(have > 0 && left > 0, "one of its quests in the log, others to take: {}", out[0]);
	assert_eq!(out[0]["title"], json!(format!("Wailing Caverns quests: {have} picked up, {left} to go")), "it stays past the banner's 10 s");
	assert_eq!(out[1], json!({ "second": false }), "once: the second time the banner's own notice goes after its 10 s");
}

// Install's Groups page: the standing answer, on a new account's full Install.
const INSTALL: &str = r#"
function key() return (HopHopQuest.UI.Welcome.Page()) end
function group(title)
	for _, g in ipairs(HopHopQuestWelcome.Groups) do
		if g.Title:GetText() == title and g.Title:IsShown() then return g end
	end
end
function choose(g, name)
	for _, c in ipairs(g.cards) do if c:IsShown() and c.Name:GetText() == name then c:Click() return true end end
	return false
end
function toGroups()
	stub.advance(3)
	for _ = 1, 12 do
		if not (HopHopQuestWelcome and HopHopQuestWelcome:IsShown()) or key() == "groups" or key() == "finish" then break end
		HopHopQuestWelcome.Next:Click()
	end
	return key()
end"#;

fn install(script: &str) -> Value {
	emitted(&RunAddon {
		stubs: vec!["stub_ui.lua"],
		addons: vec![Addon::files("HopHopQuest", &FILES)],
		// A new account: Install is due (uistub.install marks it seen).
		script: format!("uistub.install()\nHopHopQuest.DB().welcomeSeen = nil\nHopHopQuest.CharState().welcomeSeen = nil\nstub.login()\n{INSTALL}\n{script}"),
		..Default::default()
	})
	.remove(0)
}

#[test]
fn install_asks_once_whether_to_offer_dungeons_and_not_for_me_turns_the_cards_off() {
	let out = install(
		r#"
		local at = toGroups()
		local g = group("Dungeon quests")
		local names = {}
		for _, c in ipairs(g and g.cards or {}) do if c:IsShown() then names[#names + 1] = c.Name:GetText() end end
		local hero = HopHopQuestWelcome.pages.groups.Hero.Title:GetText()
		local before = HopHopQuest.Get("dungeons.headsUp")
		choose(g, "Not for me")
		emit({ at = at, hero = hero, names = names, before = before, after = HopHopQuest.Get("dungeons.headsUp") })"#,
	);
	assert_eq!(out, json!({ "at": "groups", "hero": "Groups and dungeons", "names": ["Offer each dungeon", "Not for me"], "before": true, "after": false }));
}

#[test]
fn with_the_switch_off_install_has_no_dungeon_row() {
	let out = install(
		r#"
		HopHopQuest.Set("fork.dungeonOffer", false)
		local at = toGroups()
		emit({ row = at == "groups" and group("Dungeon quests") ~= nil })"#,
	);
	assert_eq!(out, json!({ "row": false }));
}
