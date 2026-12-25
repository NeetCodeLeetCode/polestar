//! Scenarios of play in a party (tests/lua/stub_party.lua): a member who runs HopHopQuest still needs an objective that
//! is done for the player, so the group waits on the live step (Quests/Party.lua, party.waitForGroup) and its arrow
//! leads to what the member needs. Autopilot's planners (the step reorder, the arrow that takes objectives, the trips)
//! read only the player's own state: they showed a later step and took a line on the way, and the player left the member
//! the group waited for. One rule, Engine.Busy's "group wait" (Own.groupWaits), holds them all; the scenario rule
//! `group-wait-holds` checks it on every frame.
//!
//! Party keeps one route (Quests/PartyRoute.lua, fork.partyOneRoute): with a member nearby the reorder shows the guide's
//! order and the arrow takes only lines of quests a member nearby has. The scenario rule `party-one-route` checks it.

use forge_addontest::scenario::{played, AUTOPILOT_ON};

// The kobolds 140 yd south of the player (the live step), their hand-in far west, four far stops, then the wolves 35 yd
// from the player: work the arrow takes by itself, and a later step the reorder can show.
fn party_guide() -> String {
	let far = [(20.0, 20.0), (80.0, 20.0), (80.0, 80.0), (10.0, 90.0)]
		.iter()
		.map(|(x, y)| format!(r#"{{ title = "Far", goals = {{ {{ t = "goto", map = 1429, x = {x}, y = {y}, r = 10 }} }} }},"#))
		.collect::<String>();
	format!(
		r#"
HopHopQuest.RegisterGuide({{
	id = "test/way", pack = "test", title = "Way", minLevel = 1, maxLevel = 10,
	steps = {{
		{{ title = "Kobolds", goals = {{ {{ t = "kill", target = "Kobold Vermin", npc = 6, count = 10, quest = 7, oi = 1, map = 1429, x = 47.6, y = 52,
			spots = {{ {{ x = 47.6, y = 52, r = 15 }} }} }} }} }},
		{{ title = "Hand-in", goals = {{ {{ t = "turnin", quest = 7, title = "Kobold Camp Cleanup", target = "Marshal", npc = 197, map = 1429, x = 20, y = 80 }} }} }},
		{far}
		{{ title = "Wolves", goals = {{ {{ t = "kill", target = "Young Wolf", npc = 299, count = 8, quest = 33, oi = 1, map = 1429, x = 48.6, y = 46,
			spots = {{ {{ x = 48.6, y = 46, r = 15 }} }} }} }} }},
	}},
}})
QUEST = {{ ["1:1"] = 7, ["7:1"] = 33 }}
"#
	)
}

// Ana joins with the kobolds at 3 of 10, the player's kobolds are done a second later, and Ana finishes hers at 150 s.
const ANA: &str = r#"events = {
	{ at = 0, kind = "party", name = "Ana", on = { [7] = true }, text = "1|7:3/10" },
	{ at = 1, kind = "finish", quest = 7 },
	{ at = 150, kind = "party", name = "Ana", text = "1|7:10/10" },
}"#;

#[test]
fn with_autopilot_on_the_group_s_wait_holds_the_step_and_the_arrow() {
	let p = played(&party_guide(), AUTOPILOT_ON, ANA, 220);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
	// Not an empty play: the kobolds were done for the player, the group waited, and once Ana was done the route went on.
	assert!(p.stats["groupWait"].as_u64().unwrap_or(0) > 20, "the group never waited: {}", p.stats);
	assert!(p.stats["closed"].as_array().unwrap().iter().any(|q| q == 7), "{}", p.stats);
}

// The same evening with the arrow that takes objectives alone (Autopilot's levers off but that one).
#[test]
fn with_the_arrow_taking_objectives_the_group_s_wait_holds_the_arrow() {
	let p = played(&party_guide(), r#"HopHopQuest.Set("behavior.whileHereAimSeconds", 60); stub.advance(0.6)"#, ANA, 220);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
	assert!(p.stats["groupWait"].as_u64().unwrap_or(0) > 20, "the group never waited: {}", p.stats);
}

// Solo the same evening breaks nothing and never waits.
#[test]
fn solo_nothing_waits() {
	let p = played(&party_guide(), AUTOPILOT_ON, "events = {}", 120);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
	assert_eq!(p.stats["groupWait"].as_u64().unwrap_or(0), 0, "{}", p.stats);
}

// "Go on without them" (Party.GoOn) at 60 s ends the wait: Autopilot plans again at once, and the wolves come first
// (with the party's one route off: Ana has no wolves quest, so with it on the arrow leaves them).
#[test]
fn go_on_without_them_gives_the_route_back_to_autopilot() {
	let events = r#"events = {
	{ at = 0, kind = "party", name = "Ana", on = { [7] = true }, text = "1|7:3/10" },
	{ at = 1, kind = "finish", quest = 7 },
	{ at = 60, kind = "call", fn = function() HopHopQuest.Party.GoOn() end },
}"#;
	let setup = format!(r#"{AUTOPILOT_ON}; HopHopQuest.Set("fork.partyOneRoute", false); stub.advance(0.6)"#);
	let p = played(&party_guide(), &setup, events, 160);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
	let waited = p.stats["groupWait"].as_u64().unwrap_or(0);
	assert!((100..=125).contains(&waited), "the wait ends at 60 s: {waited} frames, {}", p.stats);
	assert_eq!(p.stats["places"], "7:1 1:1 7:1 2:1", "{}", p.stats);
}

// Ana is nearby on the kobolds and has no wolves quest; the group does not wait (its switch off), so only the party's
// one route keeps the player off the wolves 35 yd away.
const ANA_NEAR: &str = r#"events = {
	{ at = 0, kind = "party", name = "Ana", on = { [7] = true }, text = "1|7:3/10" },
}"#;
const NO_WAIT: &str = r#"HopHopQuest.Set("party.waitForGroup", false)"#;

#[test]
fn with_a_member_nearby_autopilot_keeps_to_the_party_s_work() {
	let setup = format!("{AUTOPILOT_ON}; {NO_WAIT}; stub.advance(0.6)");
	let p = played(&party_guide(), &setup, ANA_NEAR, 120);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
	assert!(p.stats["partyRoute"].as_u64().unwrap_or(0) > 100, "Ana was never nearby: {}", p.stats);
	assert_eq!(p.stats["held"].as_u64().unwrap_or(0), 0, "the arrow took a line Ana has no quest for: {}", p.stats);
	assert_eq!(p.stats["reorder"].as_u64().unwrap_or(0), 0, "the reorder showed a step of its own: {}", p.stats);
}

// The same evening with the switch off: the arrow takes the wolves (the scenario above is not empty).
#[test]
fn with_the_party_s_one_route_off_the_arrow_takes_the_wolves() {
	let setup = format!(r#"{AUTOPILOT_ON}; {NO_WAIT}; HopHopQuest.Set("fork.partyOneRoute", false); stub.advance(0.6)"#);
	let p = played(&party_guide(), &setup, ANA_NEAR, 120);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
	assert_eq!(p.stats["partyRoute"].as_u64().unwrap_or(0), 0, "{}", p.stats);
	assert!(p.stats["held"].as_u64().unwrap_or(0) > 0, "the arrow never took the wolves: {}", p.stats);
}

// Ana has the wolves quest too: the wolves are the party's work, and the arrow takes them.
#[test]
fn with_a_member_nearby_on_the_same_quest_the_arrow_takes_it() {
	let setup = format!("{AUTOPILOT_ON}; {NO_WAIT}; stub.advance(0.6)");
	let events = r#"events = {
	{ at = 0, kind = "party", name = "Ana", on = { [7] = true, [33] = true }, text = "1|7:3/10;33:1/8" },
}"#;
	let p = played(&party_guide(), &setup, events, 120);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
	assert!(p.stats["partyRoute"].as_u64().unwrap_or(0) > 100, "{}", p.stats);
	assert!(p.stats["held"].as_u64().unwrap_or(0) > 0, "the arrow never took the wolves Ana needs too: {}", p.stats);
}

// Party sync's wait covers the work the arrow takes on the way (Own.partyLineWaits, rule `party-line-holds`). Ana is done
// with the kobolds and needs the wolves, a line of a later step the arrow takes as the player passes (35 yd off the way). The
// player finishes the wolves in about ten seconds. Before, the group waited only for the live step's goals, so the route
// went on and Ana was left with them. Now the group waits, the arrow leads back to what Ana needs, and the wait ends when
// she is done (150 s) or the player goes on without her.
const ANA_WOLVES: &str = r#"events = {
	{ at = 0, kind = "party", name = "Ana", on = { [7] = true, [33] = true }, text = "1|7:10/10;33:1/8" },
	{ at = 150, kind = "party", name = "Ana", text = "1|33:8/8" },
}"#;

#[test]
fn the_group_waits_for_the_work_the_arrow_took_on_the_way() {
	let p = played(&party_guide(), AUTOPILOT_ON, ANA_WOLVES, 200);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
	assert!(p.stats["held"].as_u64().unwrap_or(0) > 0, "the arrow never took the wolves: {}", p.stats);
	let waited = p.stats["groupWait"].as_u64().unwrap_or(0);
	assert!(waited > 100, "the group never waited for the wolves Ana still needs: {waited} frames, {}", p.stats);
}

#[test]
fn going_on_without_them_lets_the_line_go() {
	let events = r#"events = {
	{ at = 0, kind = "party", name = "Ana", on = { [7] = true, [33] = true }, text = "1|7:10/10;33:1/8" },
	{ at = 60, kind = "call", fn = function(S) S.goneOn = true; HopHopQuest.Party.GoOn() end },
}"#;
	let p = played(&party_guide(), AUTOPILOT_ON, events, 200);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
	let waited = p.stats["groupWait"].as_u64().unwrap_or(0);
	assert!((60..=110).contains(&waited), "the wait ends at 60 s: {waited} frames, {}", p.stats);
}

// The rows of the On the way list say what the party says of their quest, as the goals of the step do.
#[test]
fn the_on_the_way_rows_say_what_the_party_says() {
	let p = played(&party_guide(), AUTOPILOT_ON, ANA_WOLVES, 30);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
	assert!(p.stats["partyRows"].as_u64().unwrap_or(0) > 0, "no row ever carried the party's counts: {}", p.stats);
}

// The party panel says what the wait is for (rule `party-panel-says-the-wait`). The group waits for Ana on the wolves, a
// line of a later step, and the party line says "Waiting on Ana". Before, her row read only the live step's goals, so it
// said nothing of the wolves. Now her row says the count of every line the group waits for (Engine.PartyLineViews).
#[test]
fn the_party_panel_says_what_a_member_needs_of_the_work_the_arrow_took() {
	let p = played(&party_guide(), AUTOPILOT_ON, ANA_WOLVES, 120);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
	let said = p.stats["lineNeeds"].as_u64().unwrap_or(0);
	assert!(said > 50, "the group never waited for Ana on the wolves: {said} frames, {}", p.stats);
}

// The party link (Quests/PartyLink.lua, fork.partyLink): the player's guide follows Ana's. Another guide of hers comes
// in the middle of a fight, so it opens only once the fight is over; the player then opens the way guide by hand, and
// Ana saying her place again does not take that pick away. The rule party-follow-waits checks it on every frame.
fn follow_guide() -> String {
	format!(
		r#"{}
HopHopQuest.RegisterGuide({{
	id = "test/other", pack = "test", title = "Other", minLevel = 1, maxLevel = 10,
	steps = {{
		{{ title = "Far", goals = {{ {{ t = "goto", map = 1429, x = 20, y = 20, r = 10 }} }} }},
		{{ title = "Farther", goals = {{ {{ t = "goto", map = 1429, x = 80, y = 20, r = 10 }} }} }},
		{{ title = "Farthest", goals = {{ {{ t = "goto", map = 1429, x = 80, y = 80, r = 10 }} }} }},
	}},
}})
function ANA_AT(id, i)
	stub.party.receive("Ana-TestRealm", "2P|" .. HopHopQuest.Party.StepKey(HopHopQuest.Guides.Get(id), i) .. "|" .. id)
end
"#,
		party_guide()
	)
}

const FOLLOW: &str = r#"events = {
	{ at = 0, kind = "party", name = "Ana", text = "1Y|0.3.6" },
	{ at = 0.5, kind = "call", fn = function() ANA_AT("test/way", 1) end },
	{ at = 1, kind = "call", fn = function() HopHopQuest.CharState().partyFollow = HopHopQuest.Party.Members()[1].key end },
	{ at = 10, kind = "fight", secs = 30 },
	{ at = 12, kind = "call", fn = function() ANA_AT("test/other", 1) end },
	{ at = 70, kind = "guide", id = "test/way" },
	{ at = 80, kind = "call", fn = function() ANA_AT("test/other", 1) end },
}"#;

// Only the guide matters here: no wait and no one route, so the arrow's own lines play as solo.
const FOLLOW_SETUP: &str = r#"HopHopQuest.Set("party.waitForGroup", false); HopHopQuest.Set("fork.partyOneRoute", false); stub.advance(0.6)"#;

#[test]
fn a_followed_member_s_guide_opens_after_the_fight_and_the_player_s_own_pick_holds() {
	let p = played(&follow_guide(), FOLLOW_SETUP, FOLLOW, 120);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
	// Not an empty play: the guide was hers from the link (1 s) to her switch in the fight (12 s), and again from the
	// fight's end (40 s) to the pick (70 s). Without the switch after the fight it would be about 20 frames.
	let followed = p.stats["followed"].as_u64().unwrap_or(0);
	assert!((70..=85).contains(&followed), "followed for {followed} frames: {}", p.stats);
}

// The rule finds the fault it is for: a link that does not wait for the fight switches the guide in it.
#[test]
fn party_follow_waits_breaks_when_the_guide_switches_in_a_fight() {
	let setup = format!("{FOLLOW_SETUP}; HopHopQuest.PartyLink.Busy = function() return nil end");
	let p = played(&follow_guide(), &setup, FOLLOW, 60);
	assert!(p.broke.iter().any(|b| b.contains("party-follow-waits")), "{:?}", p.broke);
}

// Ana is two steps into her other guide: following her passes the steps before hers. They are the route's, passed for the
// party, never the player's own skips (the rule only-hand-skips-ignore), so their work can come back on the way.
const FOLLOW_AHEAD: &str = r#"events = {
	{ at = 0, kind = "party", name = "Ana", text = "1Y|0.3.6" },
	{ at = 0.5, kind = "call", fn = function() ANA_AT("test/way", 1) end },
	{ at = 1, kind = "call", fn = function() HopHopQuest.CharState().partyFollow = HopHopQuest.Party.Members()[1].key end },
	{ at = 5, kind = "call", fn = function() ANA_AT("test/other", 3) end },
}"#;

#[test]
fn following_a_member_two_steps_into_her_guide_passes_the_steps_for_the_party_not_as_your_skips() {
	let p = played(&follow_guide(), FOLLOW_SETUP, FOLLOW_AHEAD, 40);
	assert!(p.broke.is_empty(), "{}", p.broke.join("\n"));
	assert!(p.stats["followed"].as_u64().unwrap_or(0) > 40, "never on her guide: {}", p.stats);
}

// The rule finds the fault it is for: the same jump stored as the player's skips (Engine.SkipUpTo without "party").
#[test]
fn only_hand_skips_ignore_breaks_when_a_jump_stores_the_player_s_skips() {
	let events = r#"events = {
	{ at = 5, kind = "call", fn = function() HopHopQuest.Engine.SetGuide("test/other"); HopHopQuest.Engine.SkipUpTo(3) end },
}"#;
	let p = played(&follow_guide(), FOLLOW_SETUP, events, 20);
	assert!(p.broke.iter().any(|b| b.contains("only-hand-skips-ignore")), "{:?}", p.broke);
}
