//! The "On the way" toast and the route strip (fork switch fork.onTheWayToast; addon/HopHopQuest/Core/OnTheWay.lua,
//! UI/OnTheWayToast.lua and UI/RouteStrip.lua): when the arrow that takes nearby objectives leaves the guide's next
//! stop, the guide window's strip says where the arrow leads now, and a toast for a bigger detour says what it took,
//! why, the XP and the extra walking, with Skip (the arrow has taken the line already: nothing needs a press). Skip
//! mutes the line near here and the arrow goes back to the guide. The whole addon in the stub world.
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
HopHopQuest.RegisterGuide({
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
E = HopHopQuest.Engine
w = stub.world
function at(x, y) w.moveTo(1429, x, y); stub.advance(1.2) end
local function plain(s) return ((s or ""):gsub("|c%x%x%x%x%x%x%x%x", ""):gsub("|r", "")) end
-- What the toast says, as shown: its header and its line; false while it is hidden.
function toast()
	local t = HopHopQuestOnTheWayToast
	if not (t and t:IsShown()) then return false end
	return plain(t.Head:GetText()) .. " / " .. plain(t.Text:GetText())
end
-- The guide window's strip (UI/RouteStrip.lua), as shown; false while it is hidden.
function strip()
	local f = HopHopQuest.UI.RouteStrip.Frame()
	if not (f and f:IsShown()) then return false end
	return plain(f.Text:GetText())
end
-- The advisor's two lines on the toast (fork.betterWay, Core/Advice.lua); false for one that is hidden.
function advice()
	local t = HopHopQuestOnTheWayToast
	local function line(fs) return t ~= nil and fs:IsShown() and plain(fs:GetText()) or false end
	return { says = t and line(t.Says) or false, better = t and line(t.Better) or false }
end
-- The routing report's Advice lines (UI/RoutingReportAdvice.lua): the count line, then one for each notice.
function report()
	local out = {}
	for _, l in ipairs(HopHopQuest.UI.RoutingReport.Lines()) do if l:find("^Advice") then out[#out + 1] = l end end
	return out
end
"#;

// The toast's rule for a small line (OTW.Small) is off in most tests: the stub world's line is on the way, 0 s off the
// guide's path, which the real rule takes without a toast. The tests of that rule use run_real.
const LOUD: &str = r#"HopHopQuest.OnTheWay.QUIET_SECS, HopHopQuest.OnTheWay.MIN_PCT = -1, 0"#;

pub(super) fn run(setup: &str, script: &str) -> Vec<Value> {
	run_with(&format!("{LOUD}\n{setup}"), script)
}

pub(super) fn run_real(setup: &str, script: &str) -> Vec<Value> {
	run_with(setup, script)
}

fn run_with(setup: &str, script: &str) -> Vec<Value> {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: WORLD.into(),
		addons: vec![Addon::name("HopHopQuest")],
		saved: vec![("HopHopQuest".into(), r#"HopHopQuestCharDB = { schema = 1, guide = "test/way" }"#.into())],
		script: [
			TEST_PACK,
			TEST_SOURCE,
			GUIDE,
			"stub.login()",
			r#"stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)"#,
			r#"HopHopQuest.Set("behavior.whileHereAim", true); stub.advance(0.6)"#,
			// The strip and the toast as they work with the One On the way list off. With it on, the list's first row
			// names the held line and the two step aside (the tests at the end of this file set it on).
			r#"HopHopQuest.Set("fork.onTheWayList", false)"#,
			setup,
			HELPERS,
			script,
		]
		.join("\n"),
		..Default::default()
	})
}

#[test]
fn the_toast_says_what_the_arrow_took_and_why_and_asks_for_no_press() {
	let out = run(
		"",
		r#"
		at(47.6, 62); at(47.6, 62)
		local s = E.RoutingState()
		emit({ from = s.arrowFrom, held = s.aim.held and s.aim.held.quest, toast = toast(), window = HopHopQuest.UI.GuideFrame.frame:IsVisible(),
			skip = HopHopQuestOnTheWayToast.Skip:IsShown() })
		stub.advance(8)
		emit({ from = E.RoutingState().arrowFrom, toast = toast(), held = E.HeldLine() and E.HeldLine().quest })"#,
	);
	assert_eq!(out[0]["from"], "auto", "{out:?}");
	assert_eq!(out[0]["held"], 7, "{out:?}");
	assert_eq!(out[0]["window"], true, "the toast shows while the guide window is open: {out:?}");
	let said = out[0]["toast"].as_str().unwrap_or_default();
	assert!(said.starts_with("Later in the guide, on your way / "), "{said}");
	assert!(said.contains("Kobold Vermin") && (said.contains("right on your way") || said.contains("s of extra walking")), "{said}");
	assert_eq!(out[0]["skip"], true, "the toast has Skip, the one answer that changes the route");
	assert_eq!(out[1], json!({ "from": "auto", "toast": false, "held": 7 }), "nobody pressed: the toast goes, the arrow keeps the line");
}

// A line with little walking is taken without a toast (OTW.Small), but the window still says where the arrow leads: the
// arrow never points at something the window does not name. The record still says why there was no toast. The arrow
// wears the On the way pink for a line of any size (Course.Colour): a pick-up a foot away is a line too.
#[test]
fn a_small_line_is_taken_without_a_toast_but_the_strip_still_says_where_the_arrow_leads() {
	let out = run_real(
		"",
		r#"
		local N = HopHopQuest.Nav
		local before = N.OnLine()
		at(47.6, 62); at(47.6, 62)
		stub.advance(0.5)
		local last = HopHopQuest.OnTheWay.Last()
		emit({ from = E.RoutingState().arrowFrom, toast = toast(), told = last.told or false, why = last.quiet, strip = strip(),
			line = HopHopQuest.Detour.Line() ~= nil, before = before, onLine = N.OnLine() })"#,
	);
	assert_eq!(out[0]["from"], "auto", "{out:?}");
	assert_eq!(out[0]["toast"], false, "{out:?}");
	assert_eq!(out[0]["told"], false, "{out:?}");
	assert_eq!(out[0]["why"], "10 s or less of extra walking", "{out:?}");
	assert_eq!(out[0]["strip"], "Route now: Kobold Vermin, then Young Wolf", "the arrow leads to the vermin: the window says so: {out:?}");
	assert_eq!(out[0]["line"], true, "{out:?}");
	assert_eq!(out[0]["before"], false, "on the guide: the normal colour: {out:?}");
	assert_eq!(out[0]["onLine"], true, "a line of any size is pink: {out:?}");
}

// A pick-up has no XP to count, so the 2% rule cannot pass it: it gets no toast, whatever the walking costs. The strip
// still says where the arrow leads. A line with no XP figure (the client has none) keeps its toast.
#[test]
fn a_pick_up_gets_no_toast_whatever_it_costs_in_walking() {
	let out = run_real(
		"",
		r#"
		local OTW = HopHopQuest.OnTheWay
		emit({ take = OTW.Small({ kind = "take", secs = 15 }), tiny = OTW.Small({ kind = "take", secs = 5 }),
			work = OTW.Small({ kind = "work", secs = 15 }) })"#,
	);
	assert_eq!(out[0]["take"], "a pick-up pays no XP by itself", "{out:?}");
	assert_eq!(out[0]["tiny"], "10 s or less of extra walking", "{out:?}");
	assert_eq!(out[0]["work"], Value::Null, "{out:?}");
}

#[test]
fn the_strip_follows_the_held_line_and_goes_when_the_arrow_lets_it_go() {
	let out = run(
		"",
		r#"
		emit({ before = strip() })
		at(47.6, 62); at(47.6, 62)
		stub.advance(0.5)
		emit({ held = strip(), line = E.HeldLine() and E.HeldLine().quest })
		HopHopQuestOnTheWayToast.Skip:Click()
		stub.advance(1.2)
		emit({ skipped = strip(), line = E.HeldLine() and E.HeldLine().quest or false })"#,
	);
	assert_eq!(out[0]["before"], false, "no line, no strip: {out:?}");
	assert_eq!(out[1], json!({ "held": "Route now: Kobold Vermin, then Young Wolf", "line": 7 }), "{out:?}");
	assert_eq!(out[2], json!({ "skipped": false, "line": false }), "Skip: the strip goes with the line: {out:?}");
}

// The strip has the same gap above and below it, so it never touches the goal row under it, and the toast's Skip says
// what it does (the strip's Skip, with Autopilot on, is for good: the two buttons share a name, not a meaning).
#[test]
fn the_strip_keeps_one_gap_on_both_sides_and_the_toast_skip_says_what_it_does() {
	let out = run(
		"",
		r#"
		at(47.6, 62); at(47.6, 62)
		stub.advance(0.5)
		local RS, f = HopHopQuest.UI.RouteStrip, HopHopQuest.UI.RouteStrip.Frame()
		local used = RS.Layout(300, 0)
		local _, _, _, _, top = f:GetPoint()
		local skip = HopHopQuestOnTheWayToast.Skip
		emit({ gapAbove = -top, gapBelow = used - f:GetHeight() + top, tip = skip.psTip, lines = #(skip.psTipLines or {}) })"#,
	);
	assert_eq!(out[0]["gapAbove"], out[0]["gapBelow"], "{out:?}");
	assert!(out[0]["gapAbove"].as_f64().unwrap_or(0.0) > 0.0, "{out:?}");
	assert_eq!(out[0]["tip"], "Skip", "{out:?}");
	assert_eq!(out[0]["lines"], 1, "{out:?}");
}

#[test]
fn with_the_switch_off_there_is_no_strip() {
	let out = run(
		r#"HopHopQuest.Set("fork.onTheWayToast", false); stub.advance(0.6)"#,
		r#"
		at(47.6, 62); at(47.6, 62)
		stub.advance(0.5)
		emit({ strip = strip(), from = E.RoutingState().arrowFrom })"#,
	);
	assert_eq!(out[0], json!({ "strip": false, "from": "auto" }), "{out:?}");
}

#[test]
fn skip_mutes_the_line_near_here_and_the_arrow_goes_back_to_the_guide() {
	let out = run(
		"",
		r#"
		at(47.6, 62); at(47.6, 62)
		HopHopQuestOnTheWayToast.Skip:Click()
		stub.advance(1.2)
		local s = E.RoutingState()
		emit({ from = s.arrowFrom, held = s.aim.held ~= nil, toast = toast(), lines = #E.GetWhileHereList() })"#,
	);
	assert_eq!(out[0], json!({ "from": "guide", "held": false, "toast": false, "lines": 0 }));
}

#[test]
fn with_the_switch_off_the_arrow_takes_the_line_without_a_word() {
	let out = run(
		r#"HopHopQuest.Set("fork.onTheWayToast", false); stub.advance(0.6)"#,
		r#"
		at(47.6, 62); at(47.6, 62)
		emit({ from = E.RoutingState().arrowFrom, toast = toast() })"#,
	);
	assert_eq!(out[0], json!({ "from": "auto", "toast": false }), "My features > Say on screen why the arrow leaves the guide, off");
}

// The XP the quest pays (Course.Score.QuestXp reads the client's reward for a quest in the log).
const REWARD: &str = r#"function GetQuestLogRewardXP(q) return q == 7 and 450 or 0 end"#;

#[test]
fn the_advisor_says_what_the_guide_says_and_the_better_way_and_the_report_keeps_the_answer() {
	let out = run(
		REWARD,
		r#"
		HopHopQuest.UI.GuideFrame.frame:Hide(); stub.advance(0.2)
		at(47.6, 62); at(47.6, 62)
		emit({ advice = advice(), report = report() })
		HopHopQuestOnTheWayToast.Skip:Click()
		stub.advance(1)
		emit(report())"#,
	);
	// The guide's own stop is the wolves; the better way: the vermin first, then the wolves. The three goto steps
	// between have no name, so they are not said.
	assert_eq!(out[0]["advice"], json!({ "says": "The guide says: Kill Young Wolf", "better": "Better: Kobold Vermin, then Young Wolf" }), "{out:?}");
	assert_eq!(
		out[0]["report"],
		json!([
			"Advice: on · 1 in the log: 0 taken, 0 skipped, 0 timed out, 0 let go, 0 replaced, 1 open",
			"Advice 1, 2 s ago: choice from later, reason later, quest 7 step 5, the guide's stop step 1 goal 1, about 450 XP for 0 s, 2 stops, words shown · open"
		])
	);
	assert_eq!(out[1][0], "Advice: on · 1 in the log: 0 taken, 1 skipped, 0 timed out, 0 let go, 0 replaced, 0 open", "{out:?}");
	let entry = out[1][1].as_str().unwrap_or_default();
	assert!(entry.contains(" · skip after "), "{entry}");
}

// With the guide window open, its strip says the stops; the toast leaves the same words out.
#[test]
fn with_the_window_open_the_strip_says_the_stops_and_the_toast_does_not_repeat_them() {
	let out = run(
		"",
		r#"
		at(47.6, 62); at(47.6, 62)
		stub.advance(0.5)
		emit({ strip = strip(), advice = advice() })"#,
	);
	assert_eq!(out[0]["strip"], "Route now: Kobold Vermin, then Young Wolf", "{out:?}");
	assert_eq!(out[0]["advice"], json!({ "says": false, "better": false }), "{out:?}");
}

// The gain is in the success colour, and only the gain: "Better: ..." and the XP, not the rest of the line.
#[test]
fn the_gain_is_in_the_success_colour_and_the_cost_is_not() {
	let out = run(
		REWARD,
		r#"
		HopHopQuest.UI.GuideFrame.frame:Hide(); stub.advance(0.2)
		at(47.6, 62); at(47.6, 62)
		local hex = HopHopQuest.Theme.Hex("success")
		local t = HopHopQuestOnTheWayToast
		emit({ hex = hex, better = t.Better:GetText(), says = t.Says:GetText(), body = t.Text:GetText() })"#,
	);
	let hex = out[0]["hex"].as_str().unwrap_or_default();
	let paint = |s: &str| format!("|c{hex}{s}|r");
	assert_eq!(out[0]["better"], paint("Better: Kobold Vermin, then Young Wolf"), "{out:?}");
	assert_eq!(out[0]["says"], "The guide says: Kill Young Wolf", "the guide's words are not a gain: {out:?}");
	assert!(out[0]["body"].as_str().unwrap_or_default().contains(&paint("450")), "the XP is the gain: {out:?}");
}

#[test]
fn a_toast_nobody_presses_is_logged_as_timed_out_and_skip_as_skipped() {
	let out = run(
		"",
		r#"
		at(47.6, 62); at(47.6, 62)
		stub.advance(8)
		emit({ toast = toast(), report = report() })"#,
	);
	assert_eq!(out[0]["toast"], false, "{out:?}");
	let entry = out[0]["report"][1].as_str().unwrap_or_default();
	assert!(entry.ends_with(" · timeout after 7 s"), "{entry}");
	let skip = run(
		"",
		r#"
		at(47.6, 62); at(47.6, 62)
		HopHopQuestOnTheWayToast.Skip:Click()
		stub.advance(1.2)
		emit(report())"#,
	);
	let entry = skip[0][1].as_str().unwrap_or_default();
	assert!(entry.contains(" · skip after "), "{entry}");
}

#[test]
fn with_the_advisor_off_the_toast_says_only_what_it_takes() {
	let out = run(
		r#"HopHopQuest.Set("fork.betterWay", false); stub.advance(0.6)"#,
		r#"
		at(47.6, 62); at(47.6, 62)
		emit({ advice = advice(), shown = toast() ~= false, report = report() })"#,
	);
	assert_eq!(out[0]["advice"], json!({ "says": false, "better": false }), "My features > Say what the guide says and the better way, off");
	assert_eq!(out[0]["shown"], true);
	// The log still has the toast, without the advisor's words.
	let entry = out[0]["report"][1].as_str().unwrap_or_default();
	assert!(entry.contains(", 2 stops, no words (switch off or none to say) · open"), "{entry}");
}

// The advisor's clickable name (UI/AdviceLink.lua): the toast's line opens the world map at the line's place, with a
// marker there; with the advisor's switch off, or in combat, the map stays shut.
const MAP_LINK: &str = r#"
opened = {}
C_Map.OpenWorldMap = function(map) opened[#opened + 1] = map end
AL = HopHopQuest.UI.AdviceLink
function link()
	local b = HopHopQuestOnTheWayToast and HopHopQuestOnTheWayToast.Text.psLink
	return b ~= nil and b:IsShown()
end
function marker()
	local s = AL.Shown()
	local pins = HopHopQuest.Pins.GetLayer(AL.LAYER)
	return s and { map = s.map, x = s.x, y = s.y, quest = s.quest, pins = pins and #pins or 0, tip = pins and pins[1] and pins[1].tooltip } or false
end
"#;

#[test]
fn the_toasts_name_opens_the_map_at_the_lines_place_with_a_marker() {
	let out = run(
		"",
		&format!(
			r#"{MAP_LINK}
		at(47.6, 62); at(47.6, 62)
		local shown = link()
		HopHopQuestOnTheWayToast.Text.psLink:Click()
		emit({{ link = shown, opened = opened, marker = marker() }})
		stub.inCombat = true
		AL.Clear(); opened = {{}}
		HopHopQuestOnTheWayToast.Text.psLink:Click()
		emit({{ opened = opened, marker = marker() }})"#
		),
	);
	assert_eq!(out[0]["link"], true, "{out:?}");
	assert_eq!(out[0]["opened"], json!([1429]), "{out:?}");
	assert_eq!(out[0]["marker"], json!({ "map": 1429, "x": 47.6, "y": 70, "quest": 7, "pins": 1, "tip": "Kobold Camp Cleanup" }), "the vermin's place, named by its quest");
	assert_eq!(out[1], json!({ "opened": {}, "marker": false }), "in combat the map stays shut (an empty list emits as {{}}): {out:?}");
}

#[test]
fn with_the_advisor_off_the_toasts_name_is_no_link() {
	let out = run(
		r#"HopHopQuest.Set("fork.betterWay", false); stub.advance(0.6)"#,
		&format!(
			r#"{MAP_LINK}
		at(47.6, 62); at(47.6, 62)
		local shown = link()
		AL.Show({{ map = 1429, x = 47.6, y = 70 }})
		emit({{ toast = toast() ~= false, link = shown, opened = opened, marker = marker() }})"#
		),
	);
	assert_eq!(out[0], json!({ "toast": true, "link": false, "opened": {}, "marker": false }), "an empty list emits as {{}}");
}

// The toast says the XP the quest pays, not the arrow's weight for the line: with the log nearly full the arrow counts
// a line that finishes its quest 1.5 times (Own.AIM_FINISH), and before the shared scorer the toast said 675 XP here.
// With no reward known it names no XP at all (it said a guess, 5% of a level, before).
#[test]
fn the_toast_says_the_xp_the_quest_pays_not_the_arrows_weight() {
	let out = run(
		&format!(
			r#"{REWARD}
		HopHopQuest.Compat.GetLogCap = function() return 4 end"#
		),
		r#"
		at(47.6, 62); at(47.6, 62)
		emit({ toast = toast(), xp = HopHopQuest.OnTheWay.Last().xp })"#,
	);
	assert_eq!(out[0]["xp"], 450, "{out:?}");
	assert!(out[0]["toast"].as_str().unwrap_or_default().contains("about 450 XP"), "{out:?}");
	let unknown = run("", r#"at(47.6, 62); at(47.6, 62); emit({ xp = HopHopQuest.OnTheWay.Last().xp or false })"#);
	assert_eq!(unknown[0]["xp"], false, "no reward known, no XP said: {unknown:?}");
}

// Lines taken one after the other read as one modified route: a line the arrow lets go stays said for Detour.HOLD.
#[test]
fn a_line_let_go_stays_said_for_a_moment_so_the_strip_does_not_blink() {
	let out = run(
		"",
		r#"
		at(47.6, 62); at(47.6, 62)
		stub.advance(0.5)
		HopHopQuest.OnTheWay.Let("test")
		stub.advance(0.5)
		emit({ held = E.HeldLine() ~= nil, strip = strip() })
		stub.advance(2.5)
		emit({ strip = strip() })"#,
	);
	assert_eq!(out[0], json!({ "held": false, "strip": "Route now: Kobold Vermin, then Young Wolf" }), "{out:?}");
	assert_eq!(out[1], json!({ "strip": false }), "{out:?}");
}

// One colour for an On the way line, its own: not the gain's green, not the arrow's gold, not its near green. The
// arrow's body wears it at every distance (no blend toward the near colour); the near colour stays for the arrival.
// A colour the player gave the arrow keeps the body and shows the line on a thin ring; the map's dotted lines stay pink.
#[test]
fn the_on_the_way_colour_is_its_own_and_the_arrow_wears_it_at_every_distance() {
	let out = run(
		"",
		r#"
		local T, N, A = HopHopQuest.Theme, HopHopQuest.Nav, HopHopQuest.Nav.arrow
		local function same(a, b) return math.abs(a[1] - b[1]) < 0.01 and math.abs(a[2] - b[2]) < 0.01 and math.abs(a[3] - b[3]) < 0.01 end
		local pal = T.Palette()
		local function c(name) return { T.Color(name) } end
		local function drawn() local t = A.sheet:IsShown() and A.sheet or A.body; local r, g, b = t:GetVertexColor(); return { r, g, b } end
		local before = drawn()
		at(47.6, 62); at(47.6, 62)
		stub.advance(0.5)
		local far = drawn()
		-- 26 yd from the line (1 map % of y is 20 yd here) and on top of it.
		at(47.6, 68.7)
		local near = drawn()
		local dist = N.GetDistance()
		local nearColour = { N.RGB("arrowNear") }
		local live = { N.LiveRGB("arrow", true) }
		-- Let the line go (a walk away from it), give the arrow a colour of its own (and no blend toward the near colour,
		-- so the body is that colour alone) and take the line again.
		HopHopQuest.Set("nav.arrowColor", { 0.2, 0.4, 0.9 }); HopHopQuest.Set("nav.arrowNearRange", 0)
		at(47.6, 40); at(47.6, 40); at(47.6, 62); at(47.6, 62); stub.advance(0.5)
		local own = drawn()
		local mine = { N.LiveRGB("arrow", true) }
		local trail = { N.LiveRGB("arrow", false) }
		local ring = A.LineRing()
		emit({
			apart = not same(c("detour"), c("success")) and not same(c("detour"), c("accent")) and not same(c("detour"), pal.arrowNear),
			moved = not same(before, far), farPink = same(far, c("detour")), near = math.floor(dist), nearPink = same(near, c("detour")),
			nearColourKept = same(nearColour, pal.arrowNear), live = same(live, c("detour")),
			ownBody = same(own, { 0.2, 0.4, 0.9 }), ownKept = same(mine, { 0.2, 0.4, 0.9 }), trailPink = same(trail, c("detour")),
			ring = ring ~= nil and ring:IsShown() and same({ ring:GetVertexColor() }, c("detour")),
		})"#,
	);
	assert_eq!(out[0]["apart"], true, "{out:?}");
	assert_eq!(out[0]["moved"], true, "{out:?}");
	assert_eq!(out[0]["farPink"], true, "{out:?}");
	assert_eq!(out[0]["near"], 26, "the user's distance: {out:?}");
	assert_eq!(out[0]["nearPink"], true, "pink at 26 yd, not the near colour: {out:?}");
	assert_eq!(out[0]["nearColourKept"], true, "{out:?}");
	assert_eq!(out[0]["live"], true, "{out:?}");
	assert_eq!(out[0]["ownBody"], true, "the player's own colour keeps the body: {out:?}");
	assert_eq!(out[0]["ownKept"], true, "{out:?}");
	assert_eq!(out[0]["trailPink"], true, "the dotted trail shows the line over the player's colour: {out:?}");
	assert_eq!(out[0]["ring"], true, "and the ring round the arrow: {out:?}");
}

// One pink for any line the arrow leads to, whatever its size and whichever switch carries the cue: the list on or off.
// The arrow, the map's dotted walk line and the list's stripe wear it together.
#[test]
fn the_arrow_and_the_dotted_walk_line_wear_the_pink_for_any_held_line_with_the_list_on_or_off() {
	let out = run_real(
		LIST_ON,
		r#"
		local T, N = HopHopQuest.Theme, HopHopQuest.Nav
		local function same(a, b) return math.abs(a[1] - b[1]) < 0.01 and math.abs(a[2] - b[2]) < 0.01 and math.abs(a[3] - b[3]) < 0.01 end
		local pink = { T.Color("detour") }
		at(47.6, 62); at(47.6, 62); stub.advance(0.5)
		local held = E.ListHoldsArrow()
		local on = { N.LiveRGB("arrow", true) }
		local walkOn = { HopHopQuest.RouteLines.WalkColor() }
		HopHopQuest.Set("fork.onTheWayList", false); stub.advance(0.6)
		local off = { N.LiveRGB("arrow", true) }
		local walkOff = { HopHopQuest.RouteLines.WalkColor() }
		HopHopQuest.Set("fork.onTheWayToast", false); stub.advance(0.6)
		local none = { N.LiveRGB("arrow", true) }
		emit({ held = held, onPink = same(on, pink), walkOn = same(walkOn, pink), offPink = same(off, pink), walkOff = same(walkOff, pink),
			noSwitch = same(none, pink), noSwitchLine = N.OnLine() })"#,
	);
	assert_eq!(out[0]["held"], true, "the list holds the arrow: {out:?}");
	assert_eq!(out[0]["onPink"], true, "pink with the list on: {out:?}");
	assert_eq!(out[0]["walkOn"], true, "the map's dotted walk line is pink too: {out:?}");
	assert_eq!(out[0]["offPink"], true, "pink with the list off too, whatever the line's size: {out:?}");
	assert_eq!(out[0]["walkOff"], true, "{out:?}");
	assert_eq!(out[0]["noSwitch"], false, "both switches off: the arrow keeps the guide's look: {out:?}");
	assert_eq!(out[0]["noSwitchLine"], false, "{out:?}");
}

// The routing report says what the player sees of the modified route now, and what the arrow is on with the colour it
// wears (UI/RoutingReportOnTheWay.lua).
#[test]
fn the_report_says_what_the_arrow_is_on_and_the_colour_it_wears_and_the_gates() {
	let out = run(
		"",
		r#"
		local function cues()
			for _, l in ipairs(HopHopQuest.UI.RoutingReport.Lines()) do if l:find("^Route cues") then return l end end
			return false
		end
		emit(cues())
		at(47.6, 62); at(47.6, 62)
		stub.advance(0.5)
		emit(cues())"#,
	);
	let gates = "strip held 2 s \u{b7} toast over -1 s and 0% of a level";
	assert_eq!(out[0], format!("Route cues: none showing \u{b7} arrow on guide, color normal \u{b7} {gates}"), "{out:?}");
	assert_eq!(out[1], format!("Route cues: showing quest 7, 0 s extra \u{b7} strip on screen \u{b7} arrow on took, color line pink \u{b7} {gates}"), "{out:?}");
}

// On a flight nothing can be done on the way yet: the toast waits, and the record says why. Off the flight, or with
// the switch fork.holdOnFlights off, the same line is told.
// A toast on screen follows the arrow to a new line, but not while HopHopQuest is hidden: Due returns before it sets
// `quiet`, and the follow branch took that for a line big enough.
#[test]
fn a_toast_does_not_follow_the_arrow_to_a_new_line_while_hophopquest_is_hidden() {
	let out = run(
		"",
		r#"
		local OTW = HopHopQuest.OnTheWay
		OTW.Reset()
		local told = 0
		HopHopQuest.On("ON_THE_WAY", function() told = told + 1 end)
		OTW.Took({ quest = 7, secs = 30, xp = 5, kind = "kill" })
		local first = told
		OTW.Took({ quest = 8, secs = 30, xp = 5, kind = "kill" })
		local followed = told
		local hidden = HopHopQuest.Hidden
		HopHopQuest.Hidden = function() return true end
		OTW.Took({ quest = 9, secs = 30, xp = 5, kind = "kill" })
		local whileHidden = told
		HopHopQuest.Hidden = hidden
		emit({ first = first, followed = followed, whileHidden = whileHidden })"#,
	);
	assert_eq!(out[0], json!({ "first": 1, "followed": 2, "whileHidden": 2 }), "{out:?}");
}

#[test]
fn the_toast_waits_on_a_flight() {
	let out = run(
		"",
		r#"
		local OTW = HopHopQuest.OnTheWay
		local function line() return { goal = {}, quest = 7, kind = "work", xp = 1e9, secs = 60 } end
		local r, later = {}, GetTime() + 100
		w.onTaxi = true
		local d = line()
		r.aloft, r.why = OTW.Due(d, later), d.quiet
		HopHopQuest.Set("fork.holdOnFlights", false)
		r.switchOff = OTW.Due(line(), later)
		HopHopQuest.Set("fork.holdOnFlights", true)
		w.onTaxi = false
		r.landed = OTW.Due(line(), later)
		emit(r)"#,
	);
	assert_eq!(out[0], json!({ "aloft": false, "why": "you are on a flight", "switchOff": true, "landed": true }));
}

// Hands off with Autopilot (Core/Hands.lua): no toast, so nothing to skip. The arrow
// still takes the line and the strip still says where it leads; the record says why there was no toast.
#[test]
fn with_autopilot_hands_off_there_is_no_toast_and_the_strip_and_the_arrow_stay() {
	let take = r#"
		at(47.6, 62); at(47.6, 62)
		local s = E.RoutingState()
		emit({ held = s.aim.held and s.aim.held.quest, toast = toast(), strip = strip() ~= false, why = E.HeldLine() and E.HeldLine().quiet or false })"#;
	let hands = |autopilot: bool| run(&format!(r#"HopHopQuest.FastestXP.On = function() return {autopilot} end; stub.advance(0.6)"#), take);
	let off = hands(false);
	assert_eq!(off[0]["held"], 7, "{off:?}");
	assert!(off[0]["toast"].is_string(), "Autopilot off: the toast shows as before: {off:?}");
	let on = hands(true);
	assert_eq!(on[0]["held"], 7, "the arrow still takes the line: {on:?}");
	assert_eq!(on[0]["toast"], false, "no toast: {on:?}");
	assert_eq!(on[0]["strip"], true, "the strip still says where the arrow leads: {on:?}");
	assert!(on[0]["why"].as_str().unwrap_or_default().starts_with("Autopilot decides"), "the record says why: {on:?}");
}

// With Autopilot on (Core/Hands.lua) the toast stays quiet, so the strip holds the one way to say no: a Skip at its
// end. It sends the arrow back to the guide, and the objective is never offered again on this character, also after
// the step changes. Autopilot off: no Skip on the strip (the toast has its own).
#[test]
fn with_autopilot_the_strip_has_a_skip_that_puts_the_objective_away_for_good() {
	let out = run(
		"",
		r#"
		local on = false
		HopHopQuest.FastestXP.On = function() return on end
		local function skip() local f = HopHopQuest.UI.RouteStrip.Frame(); return f ~= nil and f.Skip:IsShown() end
		at(47.6, 62); at(47.6, 62)
		stub.advance(0.5)
		emit({ strip = strip(), skip = skip() })
		on = true; HopHopQuest.Fire("SETTING_CHANGED", "behavior.fastestXp"); stub.advance(0.6)
		HopHopQuest.Fire("DETOUR_CHANGED"); stub.advance(0.6)
		emit({ strip = strip(), skip = skip(), line = E.HeldLine() and E.HeldLine().quest })
		HopHopQuest.UI.RouteStrip.Frame().Skip:Click()
		stub.advance(1.2)
		emit({ strip = strip(), line = E.HeldLine() and E.HeldLine().quest or false, never = HopHopQuestCharDB.nearbyNever })
		-- A new leg: the wolves are done and the guide moves on. The vermin are still on the way, but put away.
		-- The player walks off (past the dismiss's "near here") and comes back on the way.
		w.finish(33); stub.fire("QUEST_LOG_UPDATE"); stub.advance(1.2)
		at(47.6, 40); at(47.6, 40); stub.advance(125)
		at(47.6, 62); at(47.6, 62); stub.advance(0.5)
		emit({ line = E.HeldLine() and E.HeldLine().quest or false })
		-- Autopilot off: the hints work as before, so the skipped objective is a row again.
		on = false; HopHopQuest.Fire("SETTING_CHANGED", "behavior.fastestXp"); stub.advance(1.2)
		emit({ rows = #E.GetWhileHereList() })"#,
	);
	assert_eq!(out[4]["rows"], 1, "Autopilot off: the list is not read: {out:?}");
	assert_eq!(out[0]["skip"], false, "Autopilot off: no Skip on the strip: {out:?}");
	assert_eq!(out[1]["skip"], true, "Autopilot on: the strip has Skip: {out:?}");
	assert_eq!(out[1]["line"], 7, "{out:?}");
	assert_eq!(out[2]["strip"], false, "Skip: the arrow goes back to the guide: {out:?}");
	assert_eq!(out[2]["line"], false, "{out:?}");
	assert_eq!(out[2]["never"], json!({ "7:o1": true }), "saved for the character: {out:?}");
	assert_eq!(out[3]["line"], false, "not taken again on a later leg: {out:?}");
}

// The One On the way list on (the default). With the guide window open, the list's first row names the line the
// arrow holds, with the detour colour's stripe: the strip and the toast do not repeat it. With Autopilot on, the close
// on that row puts the objective away for good, as the strip's Skip does with the list off.
pub(super) const LIST_ON: &str = r#"HopHopQuest.Set("fork.onTheWayList", true); stub.advance(0.6)"#;

#[test]
fn with_the_list_on_its_first_row_names_the_held_line_and_the_strip_and_toast_step_aside() {
	let out = run(
		LIST_ON,
		r#"
		at(47.6, 62); at(47.6, 62)
		stub.advance(0.5)
		local GF = HopHopQuest.UI.GuideFrame
		local r = GF.here.Rows[1]
		local v = E.GetWhileHereList()[1]
		emit({ line = E.HeldLine() and E.HeldLine().quest or false, first = v and v.quest or false, held = v and v.wayHeld or false,
			stripe = r ~= nil and r.psWayStripe ~= nil and r.psWayStripe:IsShown(), strip = strip(), toast = toast(), names = HopHopQuest.UI.WayNames() })
		HopHopQuest.Set("fork.onTheWayList", false); HopHopQuest.Fire("DETOUR_CHANGED"); stub.advance(0.6)
		emit({ strip = strip(), names = HopHopQuest.UI.WayNames() })"#,
	);
	assert_eq!(out[0], json!({ "line": 7, "first": 7, "held": true, "stripe": true, "strip": false, "toast": false, "names": true }), "the row names the line, nothing repeats it: {out:?}");
	assert_eq!(out[1], json!({ "strip": "Route now: Kobold Vermin, then Young Wolf", "names": false }), "the list off: the strip says it: {out:?}");
}

#[test]
fn with_the_list_on_and_autopilot_the_close_on_the_held_row_puts_the_objective_away_for_good() {
	let out = run(
		LIST_ON,
		r#"
		HopHopQuest.FastestXP.On = function() return true end
		HopHopQuest.Fire("SETTING_CHANGED", "behavior.fastestXp"); stub.advance(0.6)
		at(47.6, 62); at(47.6, 62)
		stub.advance(0.5)
		local before = E.HeldLine() and E.HeldLine().quest or false
		HopHopQuest.UI.GuideFrame.here.Rows[1].Close:Click()
		stub.advance(1.2)
		local never = 0
		for _ in pairs(HopHopQuestCharDB.nearbyNever or {}) do never = never + 1 end
		emit({ before = before, after = E.HeldLine() and E.HeldLine().quest or false, never = never })"#,
	);
	assert_eq!(out[0], json!({ "before": 7, "after": false, "never": 1 }), "{out:?}");
}

// Skip (the row's close button) hands the arrow back to the guide, and the arrow's colour and the map's walk line go
// back to the guide's with it, with Autopilot on or off: no pink left behind a line that is let go.
#[test]
fn skipping_the_held_row_swaps_the_arrow_the_dotted_line_and_the_colour_back_to_the_guide() {
	for autopilot in [false, true] {
		let out = run_real(
			LIST_ON,
			&format!(
				r#"
		if {autopilot} then
			HopHopQuest.FastestXP.On = function() return true end
			HopHopQuest.Fire("SETTING_CHANGED", "behavior.fastestXp"); stub.advance(0.6)
		end
		local T, N = HopHopQuest.Theme, HopHopQuest.Nav
		local function same(a, b) return math.abs(a[1] - b[1]) < 0.01 and math.abs(a[2] - b[2]) < 0.01 and math.abs(a[3] - b[3]) < 0.01 end
		local pink = {{ T.Color("detour") }}
		at(47.6, 62); at(47.6, 62); stub.advance(0.5)
		local before = {{ from = E.RoutingState().arrowFrom, arrow = same({{ N.LiveRGB("arrow", true) }}, pink), walk = same({{ HopHopQuest.RouteLines.WalkColor() }}, pink) }}
		HopHopQuest.UI.GuideFrame.here.Rows[1].Close:Click()
		stub.advance(3)
		emit({{ before = before, from = E.RoutingState().arrowFrom, arrow = same({{ N.LiveRGB("arrow", true) }}, pink), walk = same({{ HopHopQuest.RouteLines.WalkColor() }}, pink), held = HopHopQuest.UI.WayNames() }})"#
			),
		);
		let o = &out[0];
		assert_eq!(o["before"]["arrow"], true, "autopilot {autopilot}: pink while held: {out:?}");
		assert_eq!(o["before"]["walk"], true, "autopilot {autopilot}: the map walk line pink while held: {out:?}");
		assert_eq!(o["from"], "guide", "autopilot {autopilot}: the arrow is back on the guide: {out:?}");
		assert_eq!(o["arrow"], false, "autopilot {autopilot}: the arrow colour is back: {out:?}");
		assert_eq!(o["walk"], false, "autopilot {autopilot}: the map walk line is back: {out:?}");
	}
}

// The routing report says how the list measures the shown lines, whether the panel is the list, and whether its
// first row is the arrow's line.
#[test]
fn the_report_says_the_list_s_counts_and_whether_its_first_row_is_the_arrow_s_line() {
	let out = run(
		LIST_ON,
		r#"
		local function line()
			for _, l in ipairs(HopHopQuest.UI.RoutingReport.Lines()) do if l:find("^On the way list") then return l end end
			return false
		end
		at(47.6, 62); at(47.6, 62)
		stub.advance(0.5)
		emit(line())
		HopHopQuest.Set("fork.onTheWayList", false); stub.advance(0.6)
		emit(line())"#,
	);
	let on = out[0].as_str().unwrap_or_default();
	assert!(on.starts_with("On the way list: 1 now,") && on.ends_with(" · its first row is the arrow's line"), "{out:?}");
	let off = out[1].as_str().unwrap_or_default();
	assert!(off.starts_with("On the way list (switch off, the panel is While you're here): ") && !off.contains("first row"), "{out:?}");
}

// The list's first row can take the held line between two layouts of the window (a poll weighs it on the way, or the
// arrow takes it back within the strip's hold), and the list then redraws only itself when its height stays. The
// strip and the toast read the list's answer again on its change (WHILE_HERE_CHANGED), so one place names the line.
#[test]
fn with_the_list_on_the_strip_and_toast_step_aside_when_the_list_takes_the_line_between_layouts() {
	let out = run(
		LIST_ON,
		r#"
		at(47.6, 62); at(47.6, 62)
		stub.advance(0.5)
		local UI, GF = HopHopQuest.UI, HopHopQuest.UI.GuideFrame
		local names = UI.WayNames
		-- The list does not hold the line at the last layout: the strip says it.
		UI.WayNames = function() return false end
		GF.Layout()
		local before = strip()
		-- The list takes it: only its change event comes.
		UI.WayNames = names
		HopHopQuest.Fire("WHILE_HERE_CHANGED")
		emit({ before = before, strip = strip(), names = UI.WayNames() })"#,
	);
	assert_eq!(out[0], json!({ "before": "Route now: Kobold Vermin, then Young Wolf", "strip": false, "names": true }), "the strip goes when the row names the line: {out:?}");
}

#[test]
fn with_the_list_on_a_toast_up_goes_when_the_list_takes_its_line() {
	let out = run(
		LIST_ON,
		r#"
		at(47.6, 62); at(47.6, 62)
		stub.advance(0.5)
		local UI = HopHopQuest.UI
		local names = UI.WayNames
		UI.WayNames = function() return false end
		UI.OnTheWayToast.Show(E.HeldLine())
		stub.advance(0.1)
		local before = toast() ~= false
		UI.WayNames = names
		HopHopQuest.Fire("WHILE_HERE_CHANGED")
		stub.advance(0.6)
		emit({ before = before, toast = toast(), names = UI.WayNames() })"#,
	);
	assert_eq!(out[0], json!({ "before": true, "toast": false, "names": true }), "the toast goes when the row names the line: {out:?}");
}

// One place names each line (the Human rogue evening of 2026-12-02, rule one-place-per-line): when the list's first row
// takes the line the strip says, whether the arrow took the line or the player switched the list on, the strip goes at
// once, not on a timer 50 ms later.
#[test]
fn when_the_list_takes_the_line_the_strip_says_the_strip_goes_at_once() {
	let out = run(
		"",
		r#"
		at(47.6, 62); at(47.6, 62)
		stub.advance(0.5)
		local before = strip()
		HopHopQuest.Set("fork.onTheWayList", true)
		emit({ before = before, strip = strip(), names = HopHopQuest.UI.WayNames() })"#,
	);
	assert_eq!(out[0], json!({ "before": "Route now: Kobold Vermin, then Young Wolf", "strip": false, "names": true }), "{out:?}");
}

// The Sepulcher report of 2026-12-02. The player skipped the line the arrow had taken and stood still: the arrow and the
// dotted line stayed on the skipped line (the release was not evaluated), so the player clicked the guide's own goal to
// bring them back. The arrow goes back to the guide's goal at once.
#[test]
fn a_skip_brings_the_arrow_back_to_the_guides_goal_at_once_while_the_player_stands_still() {
	let out = run(
		"",
		r#"
		HopHopQuest.FastestXP.On = function() return true end
		HopHopQuest.Fire("SETTING_CHANGED", "behavior.fastestXp"); stub.advance(0.6)
		at(47.6, 62); at(47.6, 62); stub.advance(0.5)
		local function key() local k = E.GetWaypoint(); return k and (k.stepIndex .. ":" .. k.goalIndex) or "none" end
		local before = key()
		E.SkipHeldLine(true)
		emit({ before = before, now = key(), from = E.RoutingState().arrowFrom })"#,
	);
	assert_eq!(out[0], json!({ "before": "5:1", "now": "1:1", "from": "guide" }), "{out:?}");
}

// A click on the goal the guide's arrow leads to anyway is no pick: it must not hold the arrow and block the objectives
// on the way. Before, the click set the arrow's pick until the step changed.
#[test]
fn a_click_on_the_guides_own_goal_is_no_pick_and_the_arrow_still_takes_what_is_on_the_way() {
	let out = run(
		"",
		r#"
		HopHopQuest.FastestXP.On = function() return true end
		HopHopQuest.Fire("SETTING_CHANGED", "behavior.fastestXp"); stub.advance(0.6)
		local ok = E.AimGoal(1, 1)
		stub.advance(0.6)
		at(47.6, 62); at(47.6, 62); stub.advance(0.5)
		emit({ ok = ok, held = E.HeldLine() and E.HeldLine().quest or false, from = E.RoutingState().arrowFrom })"#,
	);
	assert_eq!(out[0], json!({ "ok": true, "held": 7, "from": "auto" }), "{out:?}");
}

// But a click on the guide's goal while the arrow holds a line it took says "not that line": it rests until the step
// changes, and the arrow stays on the guide however often the planner polls (the report of 2026-12-03: three clicks on
// the prowlers in eight seconds, each answered by the arrow taking the kidney row again).
#[test]
fn a_click_on_the_guides_goal_while_the_arrow_holds_a_line_puts_the_line_off_until_the_step_changes() {
	let out = run(
		"",
		r#"
		HopHopQuest.FastestXP.On = function() return true end
		HopHopQuest.Fire("SETTING_CHANGED", "behavior.fastestXp"); stub.advance(0.6)
		at(47.6, 62); at(47.6, 62); stub.advance(0.5)
		local held = E.HeldLine() and E.HeldLine().quest or false
		E.AimGoal(1, 1)
		local after = {}
		for _ = 1, 8 do
			stub.advance(1.2)
			after[#after + 1] = E.HeldLine() and E.HeldLine().quest or false
		end
		emit({ held = held, after = after, from = E.RoutingState().arrowFrom })"#,
	);
	assert_eq!(out[0]["held"], json!(7), "{out:?}");
	assert_eq!(out[0]["after"], json!([false, false, false, false, false, false, false, false]), "{out:?}");
	assert_eq!(out[0]["from"], json!("guide"), "{out:?}");
}

// A pick of the player's own holds the arrow like the Back: until the level or the zone changes. A Hearthstone or a new
// zone shows the player has moved on, so the pick ends and the arrow goes back to the guide (the Sepulcher report of
// 2026-12-02: a click, then a hearth, then the arrow still led to the old pick).
#[test]
fn a_new_zone_ends_the_players_own_pick_and_the_arrow_goes_back_to_the_guide() {
	let out = run(
		"",
		r#"
		HopHopQuest.Set("behavior.whileHereAim", false); stub.advance(0.6)
		at(47.6, 62); stub.advance(0.5)
		local picked
		for i, v in ipairs(E.GetWhileHereList()) do if v.step ~= E.GetStepIndex() and not picked then picked = E.AimWhileHere(i) end end
		stub.advance(0.6)
		local from = E.RoutingState().arrowFrom
		HopHopQuest.Compat.GetUnitZone = function() return 1453 end
		stub.fire("ZONE_CHANGED_NEW_AREA"); stub.advance(1.2)
		emit({ picked = picked, from = from, after = E.RoutingState().arrowFrom })"#,
	);
	assert_eq!(out[0]["picked"], json!(true), "{out:?}");
	assert_eq!(out[0]["from"], json!("picked"), "{out:?}");
	assert_eq!(out[0]["after"], json!("guide"), "{out:?}");
}

// A dungeon quest the character did not answer Run for (Dungeons in my route: Skip) shows as a row for the player to take
// by hand, but the arrow never takes it by itself, whatever "While you're here" says about dungeons. With Run the arrow
// takes it as it would any pick-up on the way (the Sepulcher report of 2026-12-02: the arrow led to Shadowfang Keep
// quests with dungeons set to Skip).
#[test]
fn a_dungeon_quest_is_a_row_but_the_arrow_takes_it_only_when_the_player_runs_dungeons() {
	let out = run(
		"",
		r#"
		local D = HopHopQuest.Dungeons
		D.IsEnabled = function() return true end
		D.TakeNow = function()
			return { { quest = 970, title = "Into the Hall", key = "hall", name = "The Hall", minLevel = 1, maxLevel = 12, map = 36,
				giver = { kind = "npc", id = 240, name = "Marshal Dughan", map = 1429, x = 47.6, y = 69.0 } } }
		end
		HopHopQuest.Set("behavior.whileHereDungeons", true)
		HopHopQuest.Set("behavior.whileHereAim", true)
		HopHopQuest.Fire("SETTING_CHANGED", "behavior.whileHereDungeons")
		stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)
		local function listed() for _, v in ipairs(E.GetWhileHereList()) do if v.quest == 970 then return true end end return false end
		local function taken() local h = E.HeldLine(); return h ~= nil and h.quest == 970 end
		HopHopQuest.Set("behavior.dungeons", "skip")
		at(47.6, 69); at(47.6, 69); stub.advance(0.5)
		local skip = { listed = listed(), taken = taken() }
		HopHopQuest.dungeonRoute = true
		HopHopQuest.Set("behavior.dungeons", "run")
		HopHopQuest.Fire("SETTING_CHANGED", "behavior.dungeons"); stub.advance(0.6)
		at(47.6, 69); at(47.6, 69); stub.advance(0.5)
		emit({ skip = skip, run = { listed = listed(), taken = taken() } })"#,
	);
	assert_eq!(out[0]["skip"], json!({ "listed": true, "taken": false }), "{out:?}");
	assert_eq!(out[0]["run"]["taken"], json!(true), "{out:?}");
}
