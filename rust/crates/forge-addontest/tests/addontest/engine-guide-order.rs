//! The improved guide order (Core/GuideOrder.lua, data from tools/guide-order.js): a run of plain steps moves for
//! the races it was checked for, keeps every quest rule (an accept before its hand-in), changes nothing with the
//! switch off or the guard failed, and gives the moved steps no baked leg they do not own.

use forge_addontest::{emitted, Addon, RunAddon};
use serde_json::Value;

// A guide the Plus guide still moves steps in (0.5 rebuilt Tanaris, whose runs went).
const GUIDE: &str = "forever/horde/orc/01-durotar";

// Reads the guide for a character of `race`. `fork` is the body of the saved fork table. `check` is Lua that emits
// one table. The guide is read in with the switch as `fork` has it; `written` is a copy of the guide's steps as
// registered and `order(extra)` applies the overlay to a fresh copy of the steps with `extra` run first (the
// switch put on), the way a registration does.
fn run(race: &str, fork: &str, check: &str) -> Value {
	let dir = forge_addontest::run::addons_dir();
	let part = "HopHopQuest_Guides_Horde";
	let saved = format!("HopHopQuestDB = {{ schema = 1, settings = {{ fork = {{ {fork} }} }} }}; HopHopQuestCharDB = nil");
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: format!(r#"local w = stub.world; w.race, w.faction, w.level = "{race}", "Horde", 20"#),
		addons: vec![Addon::files("HopHopQuest", &["Core/Core.xml"]), Addon::dir("HopHopQuest_Guides", dir.join("HopHopQuest_Guides")), Addon::dir(part, dir.join(part))],
		saved: vec![("HopHopQuest".into(), saved)],
		script: format!(
			r#"
stub.login(); stub.advance(0.25)
local id = "{GUIDE}"
local def = HopHopQuest.Guides.Get(id)
local registered = def.steps
local function copy(list) local out = {{}} for i, s in ipairs(list) do out[i] = s end return out end
local function ids(list) local out = {{}} for i, s in ipairs(list) do out[i] = tostring(s.goals[1] and (s.goals[1].quest or s.goals[1].npc or s.goals[1].item) or s.title) .. (s.goals[1] and s.goals[1].t or "") end return out end
local function differ(a, b) local n = 0 for i = 1, math.max(#a, #b) do if a[i] ~= b[i] then n = n + 1 end end return n end
-- The overlay applied to a copy of the registered steps (the guide read in with the switch off holds the written order).
local function order(extra)
	local list = copy(registered)
	if extra then extra() end
	HopHopQuest.Set("fork.guideOrder", true)
	HopHopQuest.GuideOrder.Apply(def, list)
	return list
end
local function quests(list)
	local at = {{}}
	for i, step in ipairs(list) do
		for _, g in ipairs(step.goals or {{}}) do
			if g.quest and (g.t == "accept" or g.t == "turnin") then at[g.t .. g.quest] = at[g.t .. g.quest] or i end
		end
	end
	return at
end
{check}"#
		),
		..Default::default()
	})
	.remove(0)
}

const OFF: &str = "guideOrder = false";

#[test]
fn a_run_moves_for_its_races_and_keeps_the_quest_rules() {
	let out = run(
		"Orc",
		OFF,
		r#"
local moved = order()
local qa, qb = quests(moved), quests(registered)
local broken = 0
for key, at in pairs(qa) do
	if key:sub(1, 6) == "turnin" then
		local acc, was = qa["accept" .. key:sub(7)], qb["accept" .. key:sub(7)]
		if acc and was and acc > at and was <= qb[key] then broken = broken + 1 end
	end
end
local list = HopHopQuest.GuideOrder.Moved()
local found = false; for _, m in ipairs(list) do if m.id == id then found = true end end
emit({ found = found, changed = differ(ids(moved), ids(registered)), broken = broken, count = #moved, written = #registered })"#,
	);
	assert_eq!(out["found"], true, "{out}");
	assert!(out["changed"].as_i64().unwrap() > 0, "{out}");
	assert_eq!(out["broken"], 0, "{out}");
	assert_eq!(out["count"], out["written"], "{out}");
}

#[test]
fn the_switch_off_keeps_the_written_order_at_registration() {
	// Read in with the switch on, the guide's steps are in the new order; with it off they are the written ones.
	let on = run("Orc", "", r#"local list = HopHopQuest.GuideOrder.Moved(); emit({ moved = #list, steps = ids(registered) })"#);
	let off = run("Orc", OFF, r#"local list = HopHopQuest.GuideOrder.Moved(); emit({ moved = #list, steps = ids(registered) })"#);
	assert!(on["moved"].as_i64().unwrap() > 0, "{on}");
	assert_eq!(off["moved"], 0, "{off}");
	assert_ne!(on["steps"], off["steps"]);
}

#[test]
fn a_race_the_run_was_not_checked_for_keeps_the_written_order() {
	let out = run(
		"Orc",
		OFF,
		r#"
local moved = order(function() for _, run in ipairs(HopHopQuest.GuideOrderData[id].runs) do run.races = { "Gnome" } end end)
emit({ changed = differ(ids(moved), ids(registered)) })"#,
	);
	assert_eq!(out["changed"], 0, "{out}");
}

#[test]
fn a_changed_guide_fails_the_guard_and_keeps_its_order() {
	let out = run(
		"Orc",
		OFF,
		r#"
local run = HopHopQuest.GuideOrderData[id].runs[1]
local moved = order(function() run.sig = 1 end)
local a, b = ids(moved), ids(registered)
local changed = 0
for i = run.from, run.from + #run.order - 1 do if a[i] ~= b[i] then changed = changed + 1 end end
emit({ changed = changed })"#,
	);
	assert_eq!(out["changed"], 0, "{out}");
}

#[test]
fn a_moved_step_keeps_a_leg_only_when_its_predecessor_is_unchanged() {
	let out = run(
		"Orc",
		OFF,
		r#"
order()
local legs = {}
for p = 1, #registered + 1 do legs[p] = "L" .. p end
local kept = HopHopQuest.GuideOrder.Legs(id, legs)
local run = HopHopQuest.GuideOrderData[id].runs[1]
local from, first = run.from, run.order[1]
emit({ same = kept[from] == (first == from and legs[first] or nil), outside = kept[from - 1] == legs[from - 1], untouched = HopHopQuest.GuideOrder.Legs("no/such/guide", legs) == legs })"#,
	);
	assert_eq!(out["same"], true, "{out}");
	assert_eq!(out["outside"], true, "{out}");
	assert_eq!(out["untouched"], true, "{out}");
}
