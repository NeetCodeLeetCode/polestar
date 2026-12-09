//! A saved view of a finished step is not restored. A player who looked back at a finished step (Prev) and
//! then closed the guide or reloaded found the guide on that step: it showed "done", the arrow had nothing to
//! lead to, and the guide waited at the next step. The saved view comes back only for a step that was open or
//! skipped. Real Horde guide pack, stub world: a Tauren Druid at level 25 with "Report to Kadrak" handed in.

use forge_addontest::{emitted, Addon, RunAddon};
use serde_json::{json, Value};

const GUIDE: &str = "forever/horde/05-stonetalon-mountains";
// Step 2 of the guide is Kadrak (step 1 is for Rogues). Step 3, Into Ashenvale, is a via (a hint on the way to the
// step after it, #4467) the route passes by itself, so step 4 is the live step.
const KADRAK: u32 = 2;
const LIVE: u32 = 4;

fn run(saved: Option<&str>, script: &str) -> Value {
	let dir = forge_addontest::run::addons_dir();
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: r#"local w = stub.world
w.race, w.faction, w.class, w.className, w.level = "Tauren", "Horde", "DRUID", "DRUID", 25
w.setXP(1000, 3000)
w.complete({ 6541 })
w.moveTo(1413, 51.8, 30.5)"#
			.to_string(),
		addons: vec![
			Addon::files("HopHopQuest", &["Core/Core.xml"]),
			Addon::dir("HopHopQuest_Guides", dir.join("HopHopQuest_Guides")),
			Addon::dir("HopHopQuest_Guides_Horde", dir.join("HopHopQuest_Guides_Horde")),
		],
		saved: saved.map(|s| ("HopHopQuest".to_string(), s.to_string())).into_iter().collect(),
		script: format!(
			r#"
E = HopHopQuest.Engine
for id, b in pairs(HopHopQuest.MapFrames.era) do stub.world.addMap(id, b) end
stub.login(); stub.advance(0.25)
function settle() stub.fire("QUEST_LOG_UPDATE"); stub.advance(11) end
function at(id) for i, t in ipairs(E.GetTabs()) do if t.guideId == id then return i end end end
function view() return {{ step = E.GetStepIndex(), live = E.GetLiveStep() }} end
{script}"#
		),
		..Default::default()
	})
	.remove(0)
}

fn on(step: u32, live: u32) -> Value {
	json!({ "step": step, "live": live })
}

#[test]
fn a_guide_opened_fresh_is_on_the_live_step() {
	let out = run(None, &format!(r#"E.OpenTab("{GUIDE}"); stub.advance(0.25); settle(); emit(view())"#));
	assert_eq!(out, on(LIVE, LIVE));
}

#[test]
fn a_saved_view_of_a_finished_step_is_not_restored_on_a_reload() {
	let saved = format!(
		r#"HopHopQuestCharDB = {{ schema = 1, tabs = {{ "{GUIDE}" }}, activeTab = 1, flags = {{ started = {{ ["{GUIDE}"] = true }} }},
		pins = {{ ["{GUIDE}"] = {{ step = {KADRAK}, done = true }} }} }}"#
	);
	let out = run(Some(&saved), "settle(); emit({ view = view(), pin = HopHopQuestCharDB.pins[E.GetGuide().id] or false })");
	assert_eq!(out["view"], on(LIVE, LIVE));
	assert_eq!(out["pin"], false);
}

#[test]
fn a_saved_view_of_a_finished_step_is_not_restored_when_a_closed_guide_opens_again() {
	let saved = format!(
		r#"HopHopQuestCharDB = {{ schema = 1, tabs = {{ }}, closedTabs = {{ {{ id = "{GUIDE}", at = 1 }} }},
		pins = {{ ["{GUIDE}"] = {{ step = {KADRAK}, done = true }} }} }}"#
	);
	let out = run(Some(&saved), &format!(r#"E.OpenTab("{GUIDE}"); stub.advance(0.25); settle(); emit(view())"#));
	assert_eq!(out, on(LIVE, LIVE));
}

#[test]
fn a_saved_view_of_an_open_step_is_still_restored() {
	// Step 7 is open and ahead of the live step: a look the player left on purpose.
	let saved = format!(
		r#"HopHopQuestCharDB = {{ schema = 1, tabs = {{ "{GUIDE}" }}, activeTab = 1, flags = {{ started = {{ ["{GUIDE}"] = true }} }},
		pins = {{ ["{GUIDE}"] = {{ step = 7, done = false }} }} }}"#
	);
	let out = run(Some(&saved), "settle(); emit(view())");
	assert_eq!(out, on(7, LIVE));
}

#[test]
fn looking_back_at_a_finished_step_holds_while_the_guide_is_open_and_the_guide_comes_back_on_the_live_step() {
	let out = run(
		None,
		&format!(
			r#"
		local r = {{}}
		E.OpenTab("{GUIDE}"); stub.advance(0.25); settle()
		E.Prev(); stub.advance(0.25)
		r.looking = view()
		E.CloseTab(at("{GUIDE}")); stub.advance(0.25)
		E.ReopenClosedTab(); stub.advance(0.25)
		E.SelectTab(at("{GUIDE}"))
		settle()
		r.reopened = view()
		emit(r)"#
		),
	);
	assert_eq!(out["looking"], on(KADRAK, LIVE));
	assert_eq!(out["reopened"], on(LIVE, LIVE));
}
