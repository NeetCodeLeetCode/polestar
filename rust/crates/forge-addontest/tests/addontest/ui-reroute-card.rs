//! The first-login card of a character that has played (UI.RerouteCard in addon/HopHopQuest/UI/NextStopCard.lua, its
//! pick Core/Reroute.lua): a level 34 with three of a guide's quests in its log logs in with no guide open, HopHopQuest opens
//! that guide, and a card says what it read and where the character goes on, with Go on here and Choose another
//! guide. Once for each character, never over the install window. The whole addon on the stub world.

use forge_addontest::{emitted, Addon, RunAddon, TEST_PACK, TEST_SOURCE};
use serde_json::{json, Value};

const WORLD: &str = r#"
local w = stub.world
w.addMap(1424, { name = "Hillsbrad Foothills", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.moveTo(1424, 50, 50)
w.setZone("Hillsbrad Foothills", "")
w.race, w.raceName, w.faction, w.class, w.className = "Gnome", "Gnome", "Alliance", "WARLOCK", "Warlock"
w.level = 34
w.complete({ 301 })
"#;

const GUIDES: &str = r#"
local function guide(id, title, lo, hi, quests)
	local steps = {}
	for _, q in ipairs(quests) do
		steps[#steps + 1] = { goals = { { t = "accept", quest = q, title = "Quest " .. q, qlvl = lo } } }
		steps[#steps + 1] = { goals = { { t = "turnin", quest = q, title = "Quest " .. q } } }
	end
	HopHopQuest.RegisterGuide({ id = id, pack = "test", title = title, faction = "Alliance", minLevel = lo, maxLevel = hi, steps = steps })
end
guide("test/hills", "Hillsbrad Foothills", 30, 33, { 301, 302, 303, 304, 305 })
guide("test/thorn", "Stranglethorn Vale", 33, 36, { 401, 402, 403 })
"#;

// The install window seen on this account and character, so only the card can show.
const SEEN: &str = "HopHopQuestDB = { schema = 1, welcomeSeen = 1 }; HopHopQuestCharDB = { schema = 1, welcomeSeen = 1 }";

fn run(log: &[u32], script: &str) -> Value {
	run_with("", log, script)
}

/// `more`: guides registered with the test's own, before the login.
fn run_with(more: &str, log: &[u32], script: &str) -> Value {
	let held: String = log.iter().map(|q| format!("stub.world.onQuest({q}, {{ {{ required = 5 }} }})\n")).collect();
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: format!("{WORLD}{held}"),
		addons: vec![Addon::name("HopHopQuest")],
		saved: vec![("HopHopQuest".into(), SEEN.into())],
		script: format!(
			r#"{TEST_PACK}
{TEST_SOURCE}
{GUIDES}
{more}
E, CT, RC = HopHopQuest.Engine, HopHopQuest.UI.ClassToast, HopHopQuest.UI.RerouteCard
function card()
	local m = CT.current
	if not m then return false end
	return {{ kind = m.kind, facts = m.facts, title = m.title, lines = m.giver, route = m.route,
		act = m.act and m.act.label or false, more = m.more and m.more.label or false }}
end
stub.login()
stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)
{script}"#
		),
		..Default::default()
	})
	.remove(0)
}

#[test]
fn a_first_login_that_picked_the_guide_of_the_log_quests_says_what_it_read_and_where_to_go_on() {
	let out = run(&[302, 303, 304, 401], "RC.Look(); emit({ guide = E.GetGuide().id, card = card() })");
	assert_eq!(out["guide"], "test/hills");
	assert_eq!(
		out["card"],
		json!({
			"kind": "reroute",
			"facts": "Level 34, Hillsbrad Foothills, 4 quests in your log",
			"title": "Go on in Hillsbrad Foothills",
			"lines": "3 of your quests are in this guide, so HopHopQuest opened it for you.",
			"route": "You have done about 80% of it. Starting from your first zone would send you back for quests you left.",
			"act": "Go on here",
			"more": "Choose another guide",
		})
	);
}

#[test]
fn past_its_first_zones_with_few_log_quests_it_opens_the_guide_for_the_level_and_says_so() {
	// The race's first guide (1-10) is outgrown at 34 and one of its quests is still in the log (the catch-up from it would
	// stop there), and no guide holds three of the log's quests.
	let first = r#"HopHopQuest.RegisterGuide({ id = "test/first", pack = "test", title = "Elwynn Forest", faction = "Alliance", minLevel = 1, maxLevel = 10,
		steps = { { goals = { { t = "accept", quest = 101, title = "Quest 101", qlvl = 1 } } }, { goals = { { t = "accept", quest = 102, title = "Quest 102", qlvl = 1 } } } } })"#;
	let out = run_with(first, &[302, 401, 102], "RC.Look(); emit({ guide = E.GetGuide().id, card = card() })");
	assert_eq!(out["guide"], "test/thorn");
	assert_eq!(
		out["card"],
		json!({
			"kind": "reroute",
			"facts": "Level 34, Hillsbrad Foothills, 3 quests in your log",
			"title": "Go on in Stranglethorn Vale",
			"lines": "You are past your first zones, and this guide fits level 34, so HopHopQuest opened it for you.",
			"route": "You have done about 33% of it. Starting from your first zone would send you back for quests you left.",
			"act": "Go on here",
			"more": "Choose another guide",
		})
	);
}

#[test]
fn it_shows_once_for_a_character_and_go_on_here_keeps_the_guide() {
	let out = run(
		&[302, 303, 304],
		r#"
		RC.Look()
		local first = card() and card().kind
		CT.Act()
		local after = { card = card(), guide = E.GetGuide().id }
		RC.Look()
		emit({ first = first, after = after, again = card(), seen = HopHopQuest.CharState().rerouteCard or false })"#,
	);
	assert_eq!(out, json!({ "first": "reroute", "after": { "card": false, "guide": "test/hills" }, "again": false, "seen": true }));
}

#[test]
fn with_too_few_log_quests_or_after_the_window_there_is_no_card() {
	let few = run(&[302, 303], "RC.Look(); emit({ guide = E.GetGuide().id, card = card() })");
	assert_eq!(few["card"], false);
	let late = run(&[302, 303, 304], "local p = HopHopQuest.Reroute.Last(); p.at = p.at - RC.WINDOW - 1; RC.Look(); emit({ card = card() })");
	assert_eq!(late["card"], false);
}

#[test]
fn it_waits_while_the_install_window_is_up() {
	let out = run(
		&[302, 303, 304],
		r#"
		HopHopQuestWelcome = { IsShown = function() return true end }
		CT.Hide()
		RC.Look()
		local during = card()
		HopHopQuestWelcome = nil
		RC.Look()
		emit({ during = during, after = card() and card().kind })"#,
	);
	assert_eq!(out, json!({ "during": false, "after": "reroute" }));
}

// While the player cannot act (dead, in an instance), the card waits; the ticker shows it when the player is free
// (Core/Busy.lua, fork.holdWhenBusy).
#[test]
fn it_waits_while_the_player_is_dead_or_in_an_instance_and_shows_when_free() {
	let out = run(
		&[302, 303, 304],
		r#"
		local r = {}
		local dead = true
		UnitIsDeadOrGhost = function(unit) return unit == "player" and dead end
		CT.Hide()
		RC.Look()
		r.dead = card()
		dead = false
		stub.world.inInstance = true
		RC.Look()
		r.instance = card()
		stub.world.inInstance = false
		RC.Look()
		r.free = card() and card().kind
		emit(r)"#,
	);
	assert_eq!(out, json!({ "dead": false, "instance": false, "free": "reroute" }));
}

#[test]
fn with_the_busy_switch_off_the_card_shows_while_dead() {
	let out = run(
		&[302, 303, 304],
		r#"
		UnitIsDeadOrGhost = function(unit) return unit == "player" end
		HopHopQuest.Set("fork.holdWhenBusy", false)
		CT.Hide()
		RC.Look()
		emit({ card = card() and card().kind })"#,
	);
	assert_eq!(out["card"], "reroute");
}
