//! The cards' one rule (addon/HopHopQuest/Core/Busy.lua, Busy.CardWaits): every card on the guide window waits while
//! HopHopQuest is hidden or paused, in combat, on a flight, while the player cannot act, or while another card is up.
//! The trips' rule (Course.Busy) holds while paused. (Upstream 0.4.5 removed the class quest card these tests also checked.)
//! Real Core + Theme + UI manifests, the fake Engine of tests/lua/stub_ui.lua.

use forge_addontest::{emitted, Addon, RunAddon};
use serde_json::{json, Value};

const FILES: [&str; 3] = ["Core/Core.xml", "Theme/Theme.xml", "UI/UI.xml"];

const HEAD: &str = r#"uistub.install()
B = HopHopQuest.Busy
stub.login()
stub.advance(3)
HopHopQuest.UI.ClassToast.current = nil"#;

fn run(script: &str) -> Vec<Value> {
	emitted(&RunAddon { stubs: vec!["stub_ui.lua"], addons: vec![Addon::files("HopHopQuest", &FILES)], script: format!("{HEAD}\n{script}"), ..Default::default() })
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
