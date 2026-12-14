//! The camp kind of our own guide (Core/CampOrder.lua, data from tools/camp-order.js): a picked goal keeps only its
//! primary camps, the rest become alternatives; with either switch off, or the guard failed, the goal keeps every camp;
//! no other goal changes; a primary camp left empty by the camp release is noted for the routing report.

use forge_addontest::{emitted, Addon, RunAddon};
use serde_json::{json, Value};

const GUIDE: &str = "forever/horde/30-40/03-stranglethorn-vale";

fn run(fork: &str, check: &str) -> Value {
	let dir = forge_addontest::run::addons_dir();
	let part = "HopHopQuest_Guides_Horde";
	let saved = format!("HopHopQuestDB = {{ schema = 1, settings = {{ fork = {{ {fork} }} }} }}; HopHopQuestCharDB = nil");
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: r#"local w = stub.world; w.race, w.faction, w.level = "Tauren", "Horde", 35"#.into(),
		addons: vec![Addon::files("HopHopQuest", &["Core/Core.xml"]), Addon::dir("HopHopQuest_Guides", dir.join("HopHopQuest_Guides")), Addon::dir(part, dir.join(part))],
		saved: vec![("HopHopQuest".into(), saved)],
		script: format!(
			r#"
stub.login(); stub.advance(0.25)
local id = "{GUIDE}"
local def = HopHopQuest.Guides.Get(id)
local steps = HopHopQuest.Guides.Steps(def)
-- The goal (type, quest, objective) in the guide's steps, and its spots as "x,y" lists: primary and alternative.
local function find(t, q)
	for _, s in ipairs(steps) do for _, g in ipairs(s.goals or {{}}) do if g.t == t and g.quest == q then return g end end end
end
local function camps(g)
	local own, alt = {{}}, {{}}
	for _, s in ipairs(g.spots or {{}}) do local p = tostring(s.x) .. "," .. tostring(s.y); if s.alt then alt[#alt + 1] = p else own[#own + 1] = p end end
	table.sort(own)
	return {{ own = own, alt = #alt }}
end
{check}"#
		),
		..Default::default()
	})
	.remove(0)
}

#[test]
fn a_picked_goal_keeps_only_its_primary_camps_and_no_other_goal_changes() {
	let check = r#"
local raptors, ears = find("kill", 194), find("collect", 189)
local mine = false
for _, a in ipairs(HopHopQuest.CampOrder.Applied()) do if a.id == id then mine = true end end
emit({ raptors = camps(raptors).own, otherAlt = camps(ears).alt, otherOwn = #camps(ears).own, applied = #HopHopQuest.CampOrder.Applied(), mine = mine })"#;
	let on = run("", check);
	assert_eq!(on["raptors"], json!(["24.2,15.8", "26.6,16.8"]), "{on}");
	assert_eq!(on["mine"], true, "{on}");
	let off = run("campOrder = false", check);
	assert!(off["raptors"].as_array().unwrap().len() > 2, "{off}");
	assert_eq!(off["applied"], 0, "{off}");
	// Bloodscalp Ears are not picked since 0.5 rebuilt their camps: they are the same either way.
	assert_eq!((&on["otherAlt"], &on["otherOwn"]), (&off["otherAlt"], &off["otherOwn"]), "{on} {off}");
	let plus_off = run("guideOrder = false", check);
	assert_eq!(plus_off["applied"], 0, "{plus_off}");
}

#[test]
fn a_pick_can_make_the_guides_alternative_camps_primary() {
	// The west tiger camps are alternatives in the guide (data/guide-fixes.json); the pick keeps some of them.
	let check = r#"
local tigers = camps(find("kill", 186))
local west = false
for _, p in ipairs(tigers.own) do if p == "30.9,14.7" then west = true end end
local want = 0
for _, e in ipairs(HopHopQuest.CampOrder.Entries(id)) do if e.key == "kill:186:1" then want = #e.primary end end
emit({ own = #tigers.own, alt = tigers.alt, want = want, west = west })"#;
	let on = run("", check);
	assert_eq!(on["own"], on["want"], "{on}");
	assert_eq!(on["west"], true, "{on}");
	assert_eq!(on["own"].as_i64().unwrap() + on["alt"].as_i64().unwrap(), 19, "{on}");
	let off = run("campOrder = false", check);
	assert_eq!(off["west"], false, "{off}");
}

#[test]
fn a_guard_that_no_longer_matches_keeps_every_camp() {
	let out = run(
		"campOrder = false",
		r#"
HopHopQuest.Set("fork.campOrder", true)
HopHopQuest.CampOrderData[id] = HopHopQuest.CampOrderData[id]:gsub("([kc]%d+,%d+,)%d+", "%11")
local n = HopHopQuest.CampOrder.Apply(def, steps)
emit({ n = n, raptors = #camps(find("kill", 194)).own })"#,
	);
	assert_eq!(out["n"], 0, "{out}");
	assert!(out["raptors"].as_i64().unwrap() > 2, "{out}");
}

#[test]
fn a_primary_camp_left_empty_is_noted_for_the_report_and_others_are_not() {
	let out = run(
		"",
		r#"
local raptors = find("kill", 194)
local own, other
for _, s in ipairs(raptors.spots) do if s.alt then other = other or s else own = own or s end end
local a = HopHopQuest.CampOrder.NoteDry(raptors, own, 150)
local b = HopHopQuest.CampOrder.NoteDry(raptors, other, 150)
local c = HopHopQuest.CampOrder.NoteDry(find("collect", 189), own, 150)
local d = HopHopQuest.CampOrder.Dry()[1]
emit({ a = a, b = b, c = c, key = d.key, seconds = d.seconds })"#,
	);
	assert_eq!(out, json!({ "a": true, "b": false, "c": false, "key": "kill:194:1", "seconds": 150 }));
}
