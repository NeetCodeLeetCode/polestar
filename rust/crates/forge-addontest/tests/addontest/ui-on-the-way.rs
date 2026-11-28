//! The "On the way" toast (fork switch fork.onTheWayToast; addon/Polestar/Core/OnTheWay.lua and
//! UI/OnTheWayToast.lua): when the arrow that takes nearby objectives leaves the guide's next stop, a toast says what
//! it took, why, the XP and the extra walking, with Take and Skip, also while the guide window is open. Take makes
//! the line the player's pick; Skip mutes it near here and the arrow goes back to the guide. The whole addon in the
//! stub world.
//!
//! The world is engine-routing-state.rs's: Elwynn is 3000 yd across and 2000 yd high, the wolves (the live step)
//! are far south, and the vermin of a later step lie on the way there.

use forge_addontest::{emitted, Addon, RunAddon, TEST_PACK, TEST_SOURCE};
use serde_json::{json, Value};

const WORLD: &str = r#"
local w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.level = 5
w.zone, w.subzone = "Elwynn Forest", ""
w.moveTo(1429, 47.6, 45.1)
w.onQuest(33, { 8 }, "Wolves Across the Border")
w.onQuest(7, { { required = 10, fulfilled = 8 } }, "Kobold Camp Cleanup")
"#;

// The wolves 800 yd south, the vermin on the way 500 yd south; three goto steps put the vermin past the lookahead.
const GUIDE: &str = r#"
Polestar.RegisterGuide({
	id = "test/way", pack = "test", title = "Way", minLevel = 1, maxLevel = 10,
	steps = {
		{ title = "Wolves", goals = { { t = "kill", target = "Young Wolf", npc = 299, count = 8, quest = 33, oi = 1, map = 1429, x = 47.6, y = 85 } } },
		{ title = "Stay", goals = { { t = "goto", map = 1429, x = 47.6, y = 85, r = 10 } } },
		{ title = "Stay", goals = { { t = "goto", map = 1429, x = 47.6, y = 85, r = 10 } } },
		{ title = "Stay", goals = { { t = "goto", map = 1429, x = 47.6, y = 85, r = 10 } } },
		{ title = "Vermin", goals = { { t = "kill", target = "Kobold Vermin", npc = 6, count = 10, quest = 7, oi = 1, map = 1429, x = 47.6, y = 70 } } },
	},
})
"#;

const HELPERS: &str = r#"
E = Polestar.Engine
w = stub.world
function at(x, y) w.moveTo(1429, x, y); stub.advance(1.2) end
local function plain(s) return ((s or ""):gsub("|c%x%x%x%x%x%x%x%x", ""):gsub("|r", "")) end
-- What the toast says, as shown: its header and its line; false while it is hidden.
function toast()
	local t = PolestarOnTheWayToast
	if not (t and t:IsShown()) then return false end
	return plain(t.Head:GetText()) .. " / " .. plain(t.Text:GetText())
end
"#;

fn run(setup: &str, script: &str) -> Vec<Value> {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: WORLD.into(),
		addons: vec![Addon::name("Polestar")],
		saved: vec![("Polestar".into(), r#"PolestarCharDB = { schema = 1, guide = "test/way" }"#.into())],
		script: [
			TEST_PACK,
			TEST_SOURCE,
			GUIDE,
			"stub.login()",
			r#"stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)"#,
			r#"Polestar.Set("behavior.whileHereAim", true); stub.advance(0.6)"#,
			setup,
			HELPERS,
			script,
		]
		.join("\n"),
		..Default::default()
	})
}

#[test]
fn the_toast_says_what_the_arrow_took_and_why_and_take_makes_it_the_players_pick() {
	let out = run(
		"",
		r#"
		at(47.6, 62); at(47.6, 62)
		local s = E.RoutingState()
		emit({ from = s.arrowFrom, held = s.aim.held and s.aim.held.quest, toast = toast(), window = Polestar.UI.GuideFrame.frame:IsVisible() })
		PolestarOnTheWayToast.Take:Click()
		stub.advance(1)
		emit({ from = E.RoutingState().arrowFrom, toast = toast() })"#,
	);
	assert_eq!(out[0]["from"], "auto", "{out:?}");
	assert_eq!(out[0]["held"], 7, "{out:?}");
	assert_eq!(out[0]["window"], true, "the toast shows while the guide window is open: {out:?}");
	let said = out[0]["toast"].as_str().unwrap_or_default();
	assert!(said.starts_with("Later in the guide, on your way / "), "{said}");
	assert!(said.contains("Kobold Vermin") && (said.contains("right on your way") || said.contains("s of extra walking")), "{said}");
	assert_eq!(out[1], json!({ "from": "picked", "toast": false }), "Take: the line is the player's pick, the toast goes");
}

#[test]
fn skip_mutes_the_line_near_here_and_the_arrow_goes_back_to_the_guide() {
	let out = run(
		"",
		r#"
		at(47.6, 62); at(47.6, 62)
		PolestarOnTheWayToast.Skip:Click()
		stub.advance(1.2)
		local s = E.RoutingState()
		emit({ from = s.arrowFrom, held = s.aim.held ~= nil, toast = toast(), lines = #E.GetWhileHereList() })"#,
	);
	assert_eq!(out[0], json!({ "from": "guide", "held": false, "toast": false, "lines": 0 }));
}

#[test]
fn with_the_switch_off_the_arrow_takes_the_line_without_a_word() {
	let out = run(
		r#"Polestar.Set("fork.onTheWayToast", false); stub.advance(0.6)"#,
		r#"
		at(47.6, 62); at(47.6, 62)
		emit({ from = E.RoutingState().arrowFrom, toast = toast() })"#,
	);
	assert_eq!(out[0], json!({ "from": "auto", "toast": false }), "My features > Say on screen why the arrow leaves the guide, off");
}
