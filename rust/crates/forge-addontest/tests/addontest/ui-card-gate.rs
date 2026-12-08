//! The cards' one rule (addon/HopHopQuest/Core/Busy.lua, Busy.CardWaits): every card on the guide window waits while
//! HopHopQuest is hidden or paused, in combat, on a flight, while the player cannot act, or while another card is up.
//! The class quest heads-up (UI/ClassToast.lua) asks it too: a level-up from a kill no longer shows the card mid-fight,
//! and the card no longer replaces the card that is up. The trips' rule (Course.Busy) holds while paused.
//! Real Core + Theme + UI manifests, the fake Engine of tests/lua/stub_ui.lua.

use forge_addontest::{emitted, Addon, RunAddon};
use serde_json::{json, Value};

const FILES: [&str; 3] = ["Core/Core.xml", "Theme/Theme.xml", "UI/UI.xml"];

// The class card with one chain due; CT.Show counts what it would show.
const HEAD: &str = r#"uistub.install()
CT, B = HopHopQuest.UI.ClassToast, HopHopQuest.Busy
stub.login()
stub.advance(3)
CT.current = nil
shown = 0
CT.Candidates = function() return { 4242 } end
CT.Show = function() shown = shown + 1; CT.current = { kind = "classquest" }; return true end
function levelUp(n) stub.fire("PLAYER_LEVEL_UP", n, 0, 0, 0, 0, 0, 0, 0, 0) end"#;

fn run(script: &str) -> Vec<Value> {
	emitted(&RunAddon { stubs: vec!["stub_ui.lua"], addons: vec![Addon::files("HopHopQuest", &FILES)], script: format!("{HEAD}\n{script}"), ..Default::default() })
}

#[test]
fn a_level_up_in_a_fight_shows_the_class_card_once_the_fight_is_over() {
	let out = run(r#"
		stub.inCombat = true
		levelUp(10)
		stub.advance(1)
		emit({ during = shown, why = B.CardWaits() })
		stub.inCombat = false
		stub.fire("PLAYER_REGEN_ENABLED")
		stub.advance(B.RETRY + 1)
		emit({ after = shown })"#);
	assert_eq!(out, vec![json!({ "during": 0, "why": "combat" }), json!({ "after": 1 })]);
}

#[test]
fn the_class_card_waits_for_the_card_that_is_up_and_never_replaces_it() {
	let out = run(r#"
		CT.current = { kind = "nextstopauto" }
		levelUp(10)
		stub.advance(B.RETRY + 1)
		emit({ over = shown, kept = CT.current.kind, why = B.CardWaits(), own = B.CardWaits("nextstopauto") or false })
		CT.current = nil
		stub.advance(B.RETRY + 1)
		emit({ after = shown })"#);
	assert_eq!(out, vec![json!({ "over": 0, "kept": "nextstopauto", "why": "card", "own": false }), json!({ "after": 1 })]);
}

#[test]
fn a_pause_holds_the_cards_and_every_planner_s_trip() {
	let out = run(r#"
		HopHopQuest.SetPaused(true, "test")
		emit({ card = B.CardWaits() or false, trip = HopHopQuest.Course.TripWaits("trip") or false, player = HopHopQuest.Course.TripWaits("player") or false })
		HopHopQuest.SetPaused(false, "test")
		emit({ card = B.CardWaits() or false, trip = HopHopQuest.Course.TripWaits("trip") or false })"#);
	assert_eq!(out, vec![json!({ "card": "hidden", "trip": "paused", "player": false }), json!({ "card": false, "trip": false })]);
}
