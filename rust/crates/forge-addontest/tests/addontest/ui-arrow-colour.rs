//! The colour of the arrow follows what it is on (addon/HopHopQuest/Core/Course/Colour.lua, Nav.OnLine and Nav.LiveRGB;
//! switches fork.onTheWayToast and fork.onTheWayList). One rule says whether the arrow leads to an On the way line, taken
//! by the arrow or clicked as a row, and the arrow, the map's dotted lines and the list's stripe all ask it.
//!
//! The world is ui-on-the-way.rs's: the wolves (the live step) are far south and the vermin of a later step lie on the way
//! there, 500 yd south. One map percent of y is 20 yd.
//!
//! The report that started it (2026-12-02): the arrow was blue while it led to an On the way row 26 yd away. The arrow's
//! colour blended to the near colour inside 250 yd, and only the far colour was swapped for the pink.

use super::ui_on_the_way::{run_real, LIST_ON};
use serde_json::{json, Value};

const HELPERS: &str = r#"
local T, N, A = HopHopQuest.Theme, HopHopQuest.Nav, HopHopQuest.Nav.arrow
local function same(a, b) return math.abs(a[1] - b[1]) < 0.02 and math.abs(a[2] - b[2]) < 0.02 and math.abs(a[3] - b[3]) < 0.02 end
local pink = { T.Color("detour") }
-- The arrow's body as drawn (its own texture, not what Nav.RGB says).
local function drawn() local t = A.sheet:IsShown() and A.sheet or A.body; local r, g, b = t:GetVertexColor(); return { r, g, b } end
function isPink() return same(drawn(), pink) end
function walkPink() return same({ HopHopQuest.RouteLines.WalkColor() }, pink) end
-- Whether row i of the guide window's list wears the pink stripe.
function stripe(i)
	local here = HopHopQuest.UI.GuideFrame.here
	local r = here.Rows[i or 1]
	return here:IsShown() and r ~= nil and r:IsShown() and r.psWayStripe ~= nil and r.psWayStripe:IsShown() or false
end
-- The classes the surfaces heard, in order.
classes = {}
HopHopQuest.On("COURSE_COLOUR_CHANGED", function(class) classes[#classes + 1] = class end)
function snap(label)
	return { at = label, yards = N.GetDistance() and math.floor(N.GetDistance() + 0.5) or false, from = E.RoutingState().arrowFrom,
		pink = isPink(), walk = walkPink(), stripe = stripe(1), owner = HopHopQuest.Course.Owner() }
end
"#;

fn run(script: &str) -> Vec<Value> {
	run_real(LIST_ON, &format!("{HELPERS}\n{script}"))
}

// The user's report: a line 26 yd away, the arrow blue (the near colour). Pink at 160, 26 and 4 yd, in the drawn texture.
#[test]
fn the_arrow_is_pink_at_160_26_and_4_yards_from_the_line_it_took() {
	let out = run(r#"
		at(47.6, 62); at(47.6, 62); stub.advance(0.5)
		emit(snap("far"))
		w.moveTo(1429, 47.6, 68.7); stub.advance(1.2)
		emit(snap("26 yd"))
		w.moveTo(1429, 47.6, 69.8); stub.advance(1.2)
		emit(snap("4 yd"))"#);
	assert_eq!(out[0]["from"], "auto", "{out:?}");
	for (i, yards) in [(0, 160), (1, 26), (2, 4)] {
		assert!((out[i]["yards"].as_i64().unwrap() - yards).abs() <= 2, "the world's distance {yards}: {out:?}");
		assert_eq!(out[i]["pink"], true, "the arrow is pink at {yards} yd: {out:?}");
		assert_eq!(out[i]["walk"], true, "and so is the map's walk line: {out:?}");
		assert_eq!(out[i]["owner"], "took", "{out:?}");
	}
	assert_eq!(out[1]["stripe"], true, "the row's stripe too: {out:?}");
}

// A corpse run, a point set by hand and death are not an On the way line: the arrow, the walk line and the row's stripe
// go back to the normal colours at once, and come back when the line holds the arrow again.
#[test]
fn a_corpse_run_a_point_set_by_hand_and_death_are_not_pink() {
	let out = run(r#"
		at(47.6, 62); at(47.6, 62); stub.advance(0.5)
		emit(snap("line"))
		N.Hold(1429, 47.6, 50, "Your corpse"); stub.advance(1.2)
		emit(snap("corpse run"))
		N.Unhold(); stub.advance(1.2)
		emit(snap("back on the line"))
		N.SetTarget(1429, 47.6, 55, "Waypoint"); stub.advance(1.2)
		emit(snap("point set by hand"))
		N.ReleaseTarget(); stub.advance(1.2)
		emit(snap("released"))
		local alive = UnitIsDeadOrGhost
		UnitIsDeadOrGhost = function() return true end; stub.advance(1.2)
		emit(snap("dead, no corpse run yet"))
		UnitIsDeadOrGhost = alive; stub.advance(1.2)
		emit(snap("alive"))
		emit(classes)"#);
	let owners: Vec<_> = out[..7].iter().map(|o| (o["at"].as_str().unwrap(), o["pink"].as_bool().unwrap(), o["walk"].as_bool().unwrap(), o["stripe"].as_bool().unwrap())).collect();
	assert_eq!(
		owners,
		vec![
			("line", true, true, true),
			("corpse run", false, false, false),
			("back on the line", true, true, true),
			("point set by hand", false, false, false),
			("released", true, true, true),
			("dead, no corpse run yet", false, false, false),
			("alive", true, true, true),
		],
		"{out:?}"
	);
	assert_eq!(out[1]["owner"], "hold", "{out:?}");
	assert_eq!(out[3]["owner"], "point", "{out:?}");
	// The surfaces that paint once heard each change, and only the changes.
	assert_eq!(out[7], json!(["line", "normal", "line", "normal", "line", "normal", "line"]), "{out:?}");
}

// A row the player clicked is an On the way line, with the list on or off. A click on the guide's own goal is not.
#[test]
fn a_clicked_on_the_way_row_is_pink_and_a_click_on_the_guides_goal_is_not() {
	for list in [true, false] {
		let out = run(&format!(
			r#"
		HopHopQuest.Set("behavior.whileHereAim", false); stub.advance(0.6)
		HopHopQuest.Set("fork.onTheWayList", {list}); stub.advance(0.6)
		at(47.6, 62); at(47.6, 62); stub.advance(0.5)
		emit(snap("nothing taken"))
		E.AimWhileHere(1); stub.advance(1.2)
		emit(snap("clicked row"))
		E.AimGoal(1, 1); stub.advance(1.2)
		emit(snap("clicked the guide's goal"))"#
		));
		assert_eq!((out[0]["from"].as_str(), out[0]["pink"].as_bool()), (Some("guide"), Some(false)), "list {list}: {out:?}");
		assert_eq!((out[1]["from"].as_str(), out[1]["pink"].as_bool(), out[1]["walk"].as_bool()), (Some("picked"), Some(true), Some(true)), "list {list}: {out:?}");
		assert_eq!(out[1]["owner"], "picked", "list {list}: {out:?}");
		assert_eq!(out[1]["stripe"], json!(list), "the stripe is the list's: {list}: {out:?}");
		assert_eq!((out[2]["from"].as_str(), out[2]["pink"].as_bool(), out[2]["walk"].as_bool()), (Some("guide"), Some(false), Some(false)), "list {list}: {out:?}");
		assert_eq!(out[2]["owner"], "guide", "list {list}: {out:?}");
	}
}

// With both switches off the arrow keeps the guide's look whatever it leads to.
#[test]
fn with_both_switches_off_the_arrow_never_wears_the_pink() {
	let out = run(r#"
		HopHopQuest.Set("fork.onTheWayToast", false); HopHopQuest.Set("fork.onTheWayList", false); stub.advance(0.6)
		at(47.6, 62); at(47.6, 62); stub.advance(0.5)
		emit(snap("line"))"#);
	assert_eq!((out[0]["from"].as_str(), out[0]["pink"].as_bool(), out[0]["walk"].as_bool()), (Some("auto"), Some(false), Some(false)), "{out:?}");
}

// A colour of the player's own for a surface wins on that surface: the walk colour stays, the arrow keeps its body.
#[test]
fn a_walk_colour_of_the_players_own_stays_on_the_walk_line() {
	let out = run(r#"
		HopHopQuest.Set("nav.walkColor", { 0.1, 0.8, 0.8 }); stub.advance(0.6)
		at(47.6, 62); at(47.6, 62); stub.advance(0.5)
		local r, g, b = HopHopQuest.RouteLines.WalkColor()
		emit({ pink = isPink(), walkOwn = same({ r, g, b }, { 0.1, 0.8, 0.8 }) })"#);
	assert_eq!(out[0], json!({ "pink": true, "walkOwn": true }), "{out:?}");
}

// A row the player clicked is not an On the way line while the player is dead or on a flight, as a line the arrow took by
// itself is not (Engine.ArrowLine, one rule for both): the arrow is hidden or about to lead to the corpse, and the maps'
// dotted lines must not stay pink under it.
#[test]
fn a_clicked_row_is_not_pink_while_dead_or_on_a_flight() {
	let out = run(r#"
		HopHopQuest.Set("behavior.whileHereAim", false); stub.advance(0.6)
		at(47.6, 62); at(47.6, 62); stub.advance(0.5)
		E.AimWhileHere(1); stub.advance(1.2)
		emit(snap("clicked row"))
		local taxi = UnitOnTaxi
		UnitOnTaxi = function() return true end; stub.advance(1.2)
		emit(snap("on a flight"))
		UnitOnTaxi = taxi; stub.advance(1.2)
		emit(snap("landed"))
		local alive = UnitIsDeadOrGhost
		UnitIsDeadOrGhost = function() return true end; stub.advance(1.2)
		emit(snap("dead"))
		UnitIsDeadOrGhost = alive; stub.advance(1.2)
		emit(snap("alive"))"#);
	let rows: Vec<_> = out.iter().map(|o| (o["at"].as_str().unwrap(), o["walk"].as_bool().unwrap(), o["owner"].as_str().unwrap())).collect();
	assert_eq!(rows, vec![("clicked row", true, "picked"), ("on a flight", false, "guide"), ("landed", true, "picked"), ("dead", false, "guide"), ("alive", true, "picked"),], "{out:?}");
}

// The note under the arrow (Core/WayVerdict.lua, ArrowNote) says what to do with the line the arrow leads to, in the row's own
// words: "Clear it now" on a line the arrow took or the player clicked, "Only if passing" on the guide's goal while the list
// holds work the planner does not stop for, and nothing for a corpse run, a point set by hand or the guide's goal alone.
// The report that started it (2026-12-04): the player could not tell whether to clear the pink area first or keep walking.
#[test]
fn the_note_under_the_arrow_says_clear_it_now_on_a_taken_line_and_only_if_passing_on_the_goal() {
	let out = run(r#"
		local function note() return A.Note and A.Note() or false end
		at(47.6, 62); at(47.6, 62); stub.advance(0.5)
		emit({ at = "took", owner = HopHopQuest.Course.Owner(), note = note() })
		N.Hold(1429, 47.6, 50, "Your corpse"); stub.advance(1.2)
		emit({ at = "corpse run", owner = HopHopQuest.Course.Owner(), note = note() })
		N.Unhold(); stub.advance(1.2)
		emit({ at = "back", owner = HopHopQuest.Course.Owner(), note = note() })
		N.SetTarget(1429, 47.6, 55, "Waypoint"); stub.advance(1.2)
		emit({ at = "point by hand", owner = HopHopQuest.Course.Owner(), note = note() })
		N.ReleaseTarget(); stub.advance(1.2)
		HopHopQuest.Set("fork.onTheWayList", false); stub.advance(1.2)
		emit({ at = "list off", owner = HopHopQuest.Course.Owner(), note = note() })"#);
	assert_eq!(out[0]["note"], "Clear it now", "{out:?}");
	assert_eq!(out[1]["note"], false, "a corpse run has no note: {out:?}");
	assert_eq!(out[2]["note"], "Clear it now", "{out:?}");
	assert_eq!(out[3]["note"], false, "a point set by hand has no note: {out:?}");
	assert_eq!(out[4]["note"], false, "with the list switch off there is no note: {out:?}");
}

#[test]
fn a_clicked_row_says_clear_it_now_and_the_guides_goal_says_only_if_passing_or_nothing() {
	let out = run(r#"
		local function note() return A.Note and A.Note() or false end
		HopHopQuest.Set("behavior.whileHereAim", false); stub.advance(0.6)
		at(47.6, 62); at(47.6, 62); stub.advance(0.5)
		emit({ at = "nothing taken", owner = HopHopQuest.Course.Owner(), note = note(), pass = E.PassCount() })
		E.AimWhileHere(1); stub.advance(1.2)
		emit({ at = "clicked row", owner = HopHopQuest.Course.Owner(), note = note() })
		E.AimGoal(1, 1); stub.advance(1.2)
		emit({ at = "clicked the goal", owner = HopHopQuest.Course.Owner(), note = note(), pass = E.PassCount() })"#);
	assert_eq!(out[1]["note"], "Clear it now", "{out:?}");
	assert_eq!(out[2]["owner"], "guide", "{out:?}");
	assert_eq!(out[2]["pass"], 1, "the vermin stay in the list as work to do if passing: {out:?}");
	assert_eq!(out[2]["note"], "Only if passing", "{out:?}");
}

// The On the way heading names no goal while the arrow leads to a line (Engine.WayTo is nil: the row says where the arrow goes),
// and the Now row goes on to the guide's goal (Engine.WayNext), which the arrow comes back to. Both read the guide's own goal,
// so they agree with the arrow once it is on the goal. The report that asked (2026-12-04): "Now, the arrow leads here" did not
// say where the arrow went after it.
#[test]
fn the_now_row_goes_on_to_the_guides_goal_and_the_heading_names_none_while_the_arrow_is_on_a_line() {
	let out = run(r#"
		at(47.6, 62); at(47.6, 62); stub.advance(0.5)
		local function plain(s) return ((s or ""):gsub("|c%x%x%x%x%x%x%x%x", ""):gsub("|r", "")) end
		local function lead()
			for _, r in ipairs(HopHopQuest.UI.GuideFrame.here.Rows) do
				if r:IsShown() and r.psView and r.psView.wayLead then return plain(r.Sub:GetText()) end
			end
			return false
		end
		emit({ at = "arrow on the line", owner = HopHopQuest.Course.Owner(), to = E.WayTo() or false, next = E.WayNext() or false, lead = lead() })
		E.AimGoal(1, 1); stub.advance(1.2)
		emit({ at = "arrow on the goal", owner = HopHopQuest.Course.Owner(), to = E.WayTo() or false, next = E.WayNext() or false })"#);
	assert_eq!(out[0]["owner"], "took", "{out:?}");
	assert_eq!(out[0]["to"], false, "the heading names no goal while the arrow is on the line: {out:?}");
	let next = out[0]["next"].as_str().expect("a goal to go on to");
	let lead = out[0]["lead"].as_str().expect("the row the arrow leads to");
	assert!(lead.starts_with("Now · then ") && lead.ends_with(next), "the Now row goes on to {next}: {out:?}");
	assert_eq!(out[1]["owner"], "guide", "{out:?}");
	assert_eq!(out[1]["to"], out[1]["next"], "on the goal the heading and the row read one name: {out:?}");
	assert_eq!(out[1]["next"], out[0]["next"], "the goal does not change with the arrow: {out:?}");
}
