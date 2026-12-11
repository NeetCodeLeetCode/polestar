//! The party's counts on the On the way rows (UI.HereParty, UI.HereLine; UI/GuideFrameHere.lua) in both layouts. Standard is
//! the default window: the row's second line reads "Step 2 · Ana 3/10", and in the compact window the counts keep the line.
//! Atlas drops the step's line and keeps only the list's own words, so the counts are a reason to keep it
//! (Core.wayLine of HopHopQuest_Skins/Layouts/Atlas). The same row without a party says no names in either layout.
//!
//! The world is ui-way-colours.rs's: the wolves are the live step, the vermin of step 2 lie close by.

use forge_addontest::{emitted, Addon, RunAddon, TEST_PACK, TEST_SOURCE};
use serde_json::Value;

const WORLD: &str = r#"
local w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.level = 5
w.zone, w.subzone = "Elwynn Forest", ""
w.moveTo(1429, 47.6, 37.6)
w.onQuest(33, { 8 }, "Wolves Across the Border")
w.onQuest(7, { { required = 10, fulfilled = 8 } }, "Kobold Camp Cleanup")
"#;

const GUIDE: &str = r#"
HopHopQuest.RegisterGuide({
	id = "test/colours", pack = "test", title = "Colours", minLevel = 1, maxLevel = 10,
	steps = {
		{ title = "Wolves", goals = { { t = "kill", target = "Young Wolf", npc = 299, count = 8, quest = 33, oi = 1, map = 1429, x = 60, y = 60,
			spots = { { x = 60, y = 60, r = 15, n = 3 } } } } },
		{ title = "Vermin", goals = { { t = "kill", target = "Kobold Vermin", npc = 6, count = 10, quest = 7, oi = 1, map = 1429, x = 47.6, y = 35.1,
			spots = { { x = 47.6, y = 35.1, r = 12, n = 3 } } } } },
	},
})
"#;

// The row of quest 7: its second line (text, shown, alpha) once the window laid out.
const READ: &str = r#"
local H = HopHopQuest.UI.GuideFrame.parts.here
local out = { rows = 0 }
for _, r in ipairs(H.Rows or {}) do
	if r:IsShown() and r.Text and r.Sub then
		out.rows = out.rows + 1
		local sub = r.Sub:GetText() or ""
		if sub:find("3/10", 1, true) or sub:find("Step 2", 1, true) or r.Sub:IsShown() then
			out.sub, out.subShown, out.alpha = sub, r.Sub:IsShown(), r.Sub:GetAlpha()
		end
	end
end
emit(out)
"#;

// `list`: the On the way list's own words on the row (fork.onTheWayList); off, the row's line is the step's.
fn run(layout: &str, compact: bool, party: bool, list: bool) -> Value {
	let pick = if layout == "atlas" { "HopHopQuest.Theme.SetLayout(\"atlas\")\nstub.advance(0.5)" } else { "" };
	let join = if party { "stub.party.join(\"Ana\"); stub.advance(1); stub.party.onQuest.Ana = { [7] = true }; stub.party.receive(\"Ana-TestRealm\", \"1|7:3/10\"); stub.advance(1)" } else { "" };
	let mut addons = vec![Addon::name("HopHopQuest")];
	if layout == "atlas" {
		addons.push(Addon::name("HopHopQuest_Skins"));
	}
	let script = [
		TEST_PACK,
		TEST_SOURCE,
		GUIDE,
		r#"HopHopQuest.Set("behavior.whileHereRadius", 400); HopHopQuest.Set("behavior.whileHereAim", false)"#,
		&format!("HopHopQuest.Set(\"ui.compact\", {compact}); HopHopQuest.Set(\"fork.onTheWayList\", {list})"),
		"stub.login()",
		r#"stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)"#,
		pick,
		join,
		"stub.advance(1.5)",
		READ,
	]
	.join("\n");
	let out = emitted(&RunAddon {
		stubs: vec!["stub_world.lua", "stub_party.lua"],
		before: WORLD.into(),
		addons,
		saved: vec![("HopHopQuest".into(), r#"HopHopQuestCharDB = { schema = 1, guide = "test/colours" }"#.into())],
		script,
		..Default::default()
	});
	out[0].clone()
}

fn says_ana(v: &Value) -> bool {
	v["sub"].as_str().unwrap_or("").contains("Ana") && v["subShown"] == true && v["alpha"].as_f64().unwrap_or(0.0) > 0.5
}

#[test]
fn standard_the_row_says_what_the_party_says() {
	let v = run("standard", false, true, true);
	assert!(v["rows"].as_u64().unwrap_or(0) > 0, "no On the way row: {v}");
	assert!(says_ana(&v), "{v}");
	// Without the list's words the step stays on the line, with the counts after it.
	let plain = run("standard", false, true, false);
	assert!(says_ana(&plain) && plain["sub"].as_str().unwrap().contains("Step 2"), "{plain}");
}

#[test]
fn standard_compact_the_counts_keep_the_line() {
	for list in [true, false] {
		let v = run("standard", true, true, list);
		assert!(says_ana(&v), "list {list}: {v}");
	}
}

// Atlas keeps a row's second line only when it has words of its own: the list's, or the party's counts.
#[test]
fn atlas_the_row_says_what_the_party_says() {
	for list in [true, false] {
		let v = run("atlas", false, true, list);
		assert!(v["rows"].as_u64().unwrap_or(0) > 0, "no On the way row: {v}");
		assert!(says_ana(&v), "list {list}, the counts were drawn unseen: {v}");
	}
}

#[test]
fn without_a_party_no_layout_names_anyone() {
	for layout in ["standard", "atlas"] {
		let v = run(layout, false, false, false);
		assert!(!v["sub"].as_str().unwrap_or("").contains("Ana"), "{layout}: {v}");
	}
}
