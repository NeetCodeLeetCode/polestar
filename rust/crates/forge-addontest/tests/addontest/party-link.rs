//! The party link (Quests/PartyLink.lua, fork.partyLink): the party plays one guide, and a yes to it is remembered.
//! Accepting a member's Sync to my guide, or Join on the guide window's party line, makes your guide follow theirs;
//! their later Sync to my guide moves you with no prompt; a new guide of theirs opens in yours at their step once it
//! held a few seconds, never in a fight; a guide you pick by hand stays yours until theirs changes again; a guide built
//! for one character (Free mode, a dungeon's pick-up run) is never followed. The party line offers one action: Sync
//! party when you lead, Join when another leads on another guide. The same guides and party as party-sync.rs.

use crate::party_sync::{run, MAGE_ANA};
use serde_json::json;

// The helpers the tests share: Elsewhere's place, a guide built for one character, the link's state.
const HELPERS: &str = r#"
local L = HopHopQuest.PartyLink
local EL = "forever/alliance/human/01-elsewhere"
local function atIn(id, i) return P.StepKey(HopHopQuest.Guides.Get(id), i) .. "|" .. id end
local function lookup()
	HopHopQuest.RegisterGuide({
		id = "lookup/pickup/test-stronghold", pack = "lookup", title = "Test Stronghold", category = "Lookup",
		author = "HopHopQuest", version = 1, lookup = { kind = "pickup", id = "test-stronghold" },
		steps = { { title = "Somewhere", goals = { { t = "goto", text = "Somewhere", map = 1429, x = 40.0, y = 40.0 } } } },
	})
	return "lookup/pickup/test-stronghold"
end
local function said(text)
	for _, m in ipairs(stub.messages) do
		if m:find(text, 1, true) then return true end
	end
	return false
end
"#;

fn link(script: &str) -> Vec<serde_json::Value> {
	run("", MAGE_ANA, &format!("{HELPERS}\n{script}"))
}

#[test]
fn link_a_yes_to_her_sync_is_remembered_and_her_next_sync_moves_you_with_no_prompt() {
	let out = link(
		r#"
w.accept(783, {}, "A Threat Within")
w.accept(7, { { text = "Kobold Vermin slain: 0/10", required = 10 } }, "Kobold Camp Cleanup")
stub.advance(1)
p.receive("Ana-TestRealm", "2G|" .. at(4))
local pr = prompt()
local text = pr.args[1]
dialog().OnAccept(nil, pr.args[3])
stub.advance(0.5)
emit({ prompt = text, follows = L.Follows() ~= nil, told = said("Your guide now follows Ana's"), skipped = skipped() })
local popups = #stub.popups
p.sent = {}
stub.advance(31)
p.receive("Ana-TestRealm", "2G|" .. at(6))
stub.advance(0.5)
emit({ popups = #stub.popups - popups, skipped = skipped(), sent = texts() })"#,
	);
	let prompt = out[0]["prompt"].as_str().unwrap();
	assert!(prompt.starts_with("Ana asks you to sync to their guide.\n\nAccepting also keeps your guide on Ana's while you play together, with no more prompts."), "{prompt}");
	assert_eq!(out[0]["follows"], true);
	assert_eq!(out[0]["skipped"], json!([2]), "the first yes: up to her kobolds, Llane (your Warrior's own step) stays yours");
	assert_eq!(out[0]["told"], true, "chat says the guide follows hers now, and how to stop it");
	// Up to her step: the steps before it skipped, but Llane, your Warrior's own step the Mage never had, stays yours.
	assert_eq!(out[1], json!({ "popups": 0, "skipped": [2, 4, 5], "sent": ["2A|y"] }), "no second prompt: moved to her step and answered yes");
}

#[test]
fn link_your_guide_follows_her_new_guide_once_it_holds_never_in_a_fight_and_a_hand_pick_stays() {
	let out = link(
		r#"
p.receive("Ana-TestRealm", "2P|" .. at(2))
stub.advance(1)
HopHopQuest.CharState().partyFollow = P.Members()[1].key
L.Look()
stub.advance(1)
local o = { E.GetGuide().id }
stub.inCombat = true
p.receive("Ana-TestRealm", "2P|" .. atIn(EL, 1))
stub.advance(2)
o[2] = E.GetGuide().id
stub.advance(10)
o[3] = E.GetGuide().id
stub.inCombat = false
stub.fire("PLAYER_REGEN_ENABLED")
stub.advance(1)
o[4] = E.GetGuide().id
-- Your own pick: Northshire again. Her place said again changes nothing.
E.SetGuide(G)
stub.advance(1)
p.receive("Ana-TestRealm", "2P|" .. atIn(EL, 1))
stub.advance(10)
o[5] = E.GetGuide().id
-- She goes back to Northshire (yours), then Elsewhere again: that is new, and yours follows.
p.receive("Ana-TestRealm", "2P|" .. at(2))
stub.advance(10)
p.receive("Ana-TestRealm", "2P|" .. atIn(EL, 1))
stub.advance(10)
o[6] = E.GetGuide().id
emit(o)"#,
	);
	let g = "forever/alliance/human/01-northshire";
	let el = "forever/alliance/human/01-elsewhere";
	assert_eq!(out[0], json!([g, g, g, el, g, el]), "same guide: nothing; her new guide waits a few seconds and the fight; your pick holds until hers changes");
}

#[test]
fn link_a_guide_built_for_one_character_is_never_followed() {
	let out = link(
		r#"
local id = lookup()
p.receive("Ana-TestRealm", "2P|" .. at(2))
stub.advance(1)
HopHopQuest.CharState().partyFollow = P.Members()[1].key
L.Look()
p.receive("Ana-TestRealm", "2P|" .. atIn(id, 1))
stub.advance(20)
emit(E.GetGuide().id)"#,
	);
	assert_eq!(out[0], "forever/alliance/human/01-northshire");
}

// The report that asked for this: one player on a guide, the other in Free mode (a guide built for one character), the
// party panel closed. The party line offers each the one thing that brings them together.
#[test]
fn link_the_party_line_offers_join_from_a_guide_built_for_you_and_sync_party_to_the_leader() {
	let out = link(
		r#"
local id = lookup()
E.SetGuide(id)
stub.advance(0.5)
p.receive("Ana-TestRealm", "2P|" .. at(4))
stub.advance(1)
local a = L.Action()
local o = { label = a and a.label or false, line = a and a.line or false }
HopHopQuest.UI.GuideFrame.Update()
local GF = HopHopQuest.UI.GuideFrame
GF.UpdateParty()
o.shown, o.link, o.text = GF.party.Act:IsShown(), GF.party.Act.Label:GetText(), GF.party.Text:GetText()
-- The click on the party line's link.
GF.party.Act:Click()
stub.advance(0.5)
GF.UpdateParty()
o.linkAfter = GF.party.Act:IsShown()
o.guide, o.follows = E.GetGuide().id, L.Follows() ~= nil
o.after = L.Action() or false
emit(o)
-- Now you lead on Northshire, and Ana is on a guide built for her: Sync party.
HopHopQuest.CharState().partyFollow = nil
p.receive("Ana-TestRealm", "2P|" .. atIn(id, 1))
stub.advance(1)
local b = L.Action()
emit({ label = b and b.label or false, line = b and b.line or false })"#,
	);
	assert_eq!(out[0]["label"], "Join Ana");
	assert_eq!(out[0]["line"], "Ana: other guide");
	assert_eq!(out[0]["shown"], true, "{}", out[0]);
	assert_eq!(out[0]["link"], "Join Ana", "the guide window's party line offers it, the party panel closed or not");
	assert!(out[0]["text"].as_str().unwrap().contains("Ana: other guide"), "{}", out[0]);
	assert_eq!(out[0]["linkAfter"], false, "{}", out[0]);
	assert_eq!(out[0]["guide"], "forever/alliance/human/01-northshire");
	assert_eq!(out[0]["follows"], true, "Join follows her from now on");
	assert_eq!(out[0]["after"], false, "on her step: nothing more to offer");
	assert_eq!(out[1], json!({ "label": "Sync party", "line": "Ana: other guide" }));
}

#[test]
fn link_pressing_sync_yourself_ends_the_follow() {
	let out = link(
		r#"
p.receive("Ana-TestRealm", "2P|" .. at(2))
stub.advance(1)
HopHopQuest.CharState().partyFollow = P.Members()[1].key
local before = L.Follows() ~= nil
P.RequestSync()
emit({ before, L.Follows() or false, said("You lead now") })"#,
	);
	assert_eq!(out[0], json!([true, false, true]));
}

#[test]
fn link_off_every_sync_asks_and_the_party_line_offers_nothing() {
	let out = link(
		r#"
HopHopQuest.Set("fork.partyLink", false)
stub.advance(0.5)
p.receive("Ana-TestRealm", "2G|" .. at(4))
local pr = prompt()
local text = pr.args[1]
dialog().OnAccept(nil, pr.args[3])
stub.advance(0.5)
local popups = #stub.popups
stub.advance(31)
p.receive("Ana-TestRealm", "2G|" .. at(6))
stub.advance(0.5)
p.receive("Ana-TestRealm", "2P|" .. atIn(EL, 1))
stub.advance(1)
emit({ linked = text:find("Accepting also", 1, true) ~= nil, follows = HopHopQuest.CharState().partyFollow or false,
	prompts = #stub.popups - popups, action = L.Action() or false })"#,
	);
	assert_eq!(out[0], json!({ "linked": false, "follows": false, "prompts": 1, "action": false }));
}

// Only a hand skip ignores a step: the steps a sync passes are the route's, passed for the party. None is the player's
// own skip, the step list says why it was passed, and one undo still takes the sync back.
#[test]
fn link_the_steps_a_sync_passes_are_passed_for_the_party_not_the_player_s_skips() {
	let out = link(
		r#"
w.accept(783, {}, "A Threat Within")
w.accept(7, { { text = "Kobold Vermin slain: 0/10", required = 10 } }, "Kobold Camp Cleanup")
stub.advance(1)
p.receive("Ana-TestRealm", "2G|" .. at(6))
local pr = prompt()
dialog().OnAccept(nil, pr.args[3])
stub.advance(0.5)
local view = E.GetStepView(4, true)
emit({ skipped = skipped(), hand = #E.SkippedSteps(), passed = view and view.passed or false })
E.Unskip(2)
stub.advance(0.5)
emit({ skipped = #skipped(), passedMarks = HopHopQuest.CharState().partyPassed or false })"#,
	);
	assert_eq!(out[0], json!({ "skipped": [2, 4, 5], "hand": 0, "passed": "Passed to join your party's step" }));
	assert_eq!(out[1], json!({ "skipped": 0, "passedMarks": false }), "the undo takes the steps and their marks back");
}
