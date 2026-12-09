//! "While you're here" in the guide window (addon/HopHopQuest/UI/GuideFrame.lua, fillHere), the toast while the window
//! is hidden (UI/WhileHere.lua), the maps (Nav/Layers.lua), and its options (UI/Options.lua), end to end: the real
//! addon in the stub world with a guide registered in Lua. The engine side is in engine-while-here.rs.

use forge_addontest::{emitted, Addon, RunAddon, TEST_PACK, TEST_SOURCE};
use serde_json::{json, Value};

const WORLD: &str = r#"
local w = stub.world
w.addMap(1429, { name = "Elwynn Forest", c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 })
w.level = 5
w.zone, w.subzone = "Elwynn Forest", ""
w.moveTo(1429, 47.6, 70.0) -- 700 yd from the vermin: nothing in reach at any radius
w.onQuest(33, { 8 }, "Wolves Across the Border")
w.onQuest(7, { { required = 10, fulfilled = 8 } }, "Kobold Camp Cleanup")
w.onQuest(60, { { text = "Large Candle: 1/3", type = "item", required = 3, fulfilled = 1 } }, "Candles")
"#;

// 1 (live) kill 8 wolves far away · 2 kill 10 vermin (8 done) at 47.6,35.1 · 3 collect 3 candles (1 done) in two
// spawn areas around 52,35.
const GUIDE: &str = r#"
HopHopQuest.RegisterGuide({
	id = "test/here", pack = "test", title = "Here", minLevel = 1, maxLevel = 10,
	steps = {
		{ title = "Wolves", goals = { { t = "kill", target = "Young Wolf", npc = 299, count = 8, quest = 33, oi = 1, map = 1429, x = 60, y = 60 } } },
		{ title = "Vermin", goals = { { t = "kill", target = "Kobold Vermin", npc = 6, count = 10, quest = 7, oi = 1, map = 1429, x = 47.6, y = 35.1 } } },
		{ title = "Candles", goals = { { t = "collect", item = 772, itemName = "Large Candle", count = 3, quest = 60, oi = 1, map = 1429, x = 52.0, y = 35.1,
			spots = { { x = 52.0, y = 35.1, r = 15, n = 3 }, { x = 53.0, y = 36.0, r = 10, n = 2 } } } } },
	},
})
"#;

const HELPERS: &str = r#"
local w = stub.world
local E, GF = HopHopQuest.Engine, HopHopQuest.UI.GuideFrame
local H = GF.parts.here
local function plain(s) return ((s or ""):gsub("|c%x%x%x%x%x%x%x%x", ""):gsub("|r", "")) end
local function top(f) local _, _, _, _, y = f:GetPoint(1); return y end
local function row(i) return H.Rows[i or 1] end
local function line()
	local r = row(1)
	return { shown = H:IsShown(), text = r and plain(r.Text:GetText()) or false, label = plain(H.Label:GetText()), sub = r and r.Sub:GetText() or false,
		dist = r and r.Dist:GetText() or false, top = H:IsShown() and top(H) or false, after = GF.parts.after:IsShown() and top(GF.parts.after) or false }
end
-- What the toast says: its header, then its line, as shown (the house look's band over the card, else the card).
local function toast()
	local t = HopHopQuestWhileHereToast
	if not (t and t:IsShown()) then return false end
	local p = (t.psHouse and t.psHouse:IsShown()) and t.psHouse or t
	return plain(p.Head:GetText()) .. " / " .. plain(p.Text:GetText())
end
"#;

// The distances below are measured against a 60 yd radius (the default is 250), set before login so no line
// shows from where the player starts.
fn run(before_login: &str, script: &str) -> Vec<Value> {
	run_with(&format!("{before_login}\nHopHopQuest.Set(\"behavior.whileHereRadius\", 60)"), "", script)
}

fn run_with(before_login: &str, setup: &str, script: &str) -> Vec<Value> {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: WORLD.into(),
		addons: vec![Addon::name("HopHopQuest")],
		saved: vec![("HopHopQuest".into(), r#"HopHopQuestCharDB = { schema = 1, guide = "test/here" }"#.into())],
		script: [TEST_PACK, TEST_SOURCE, GUIDE, before_login, "stub.login()", r#"stub.fire("QUEST_LOG_UPDATE"); stub.advance(0.6)"#, setup, HELPERS, script].join("\n"),
		..Default::default()
	})
}

#[test]
fn the_line_slides_in_between_the_goals_and_then_a_click_points_the_arrow_a_right_click_dismisses_it() {
	let out = run(
		"",
		r#"
		emit(line())
		w.moveTo(1429, 47.6, 37.6); stub.advance(0.55)
		local sliding = { HopHopQuest.Anim.IsRunning(H.Body, "alpha"), HopHopQuest.Anim.IsRunning(H.Body, "offsetX") }
		stub.advance(0.5)
		emit({ line = line(), sliding = sliding, alpha = H.Body:GetAlpha(), toast = toast() })
		local R = row(1)
		R:GetScript("OnClick")(R, "LeftButton"); stub.advance(0.2)
		local t = HopHopQuest.Nav.GetTarget()
		emit(t and { t.stepIndex, t.goalIndex } or false)
		R:GetScript("OnClick")(R, "RightButton"); stub.advance(0.05)
		local leaving = { H:IsShown(), HopHopQuest.Anim.IsRunning(H.Body, "alpha") }
		stub.advance(0.4)
		t = HopHopQuest.Nav.GetTarget()
		emit({ leaving = leaving, shown = H:IsShown(), engine = E.GetWhileHere() == nil, target = t and { t.stepIndex, t.goalIndex } or false })
	"#,
	);
	assert_eq!(out[0]["shown"], false, "nothing close by");
	let shown = &out[1];
	assert_eq!(shown["line"]["shown"], true);
	assert_eq!(shown["line"]["label"], "On the way  \u{b7}  -> Young Wolf", "the panel's own label (One On the way list, on by default), then the goal the work is on the way to");
	assert_eq!(shown["line"]["text"], "Kill Kobold Vermin  8/10", "the row reads as the step's goal rows");
	assert!(shown["line"]["sub"].as_str().unwrap().contains("If passing"), "the One On the way list's words (Core/WayVerdict.lua): step 2 is on the way, no stop of the arrow's: {shown}");
	assert_eq!(shown["line"]["dist"], "50 yd");
	assert!(shown["line"]["after"].is_number(), "\"Then:\" shows: {shown}");
	assert!(shown["line"]["top"].as_f64().unwrap() > shown["line"]["after"].as_f64().unwrap(), "the line sits above \"Then:\": {shown}");
	assert_eq!(shown["sliding"], json!([true, true]), "it slides in as it fades in");
	assert_eq!(shown["alpha"], 1);
	assert_eq!(shown["toast"], false, "the window shows it: no toast");
	assert_eq!(out[2], json!([2, 1]), "a click leads the arrow to the vermin");
	let gone = &out[3];
	assert_eq!(gone["leaving"], json!([true, true]), "it fades out before the window closes the gap");
	assert_eq!(gone["shown"], false);
	assert_eq!(gone["engine"], true);
	assert_eq!(gone["target"], json!([1, 1]), "the arrow is back on the step's wolves");
}

// Show in quest log: where the client can open the quest log at a quest, a right-click opens a menu, the quest log at
// the line's quest and "Not now", which dismisses it as the right-click did on its own; the tooltip says so.
#[test]
fn a_right_click_offers_show_in_quest_log_and_not_now() {
	let out = run(
		"",
		r#"
		local opened = {}
		local selected
		C_QuestLog.SetSelectedQuest = function(q) selected = q end
		C_Map.OpenWorldMap = function() opened[#opened + 1] = selected end
		local function menu()
			local out = {}
			for _, r in ipairs(HopHopQuestMenu.rows) do if r:IsShown() then out[#out + 1] = r.Text:GetText() end end
			return out
		end
		local function pick(text) for _, r in ipairs(HopHopQuestMenu.rows) do if r:IsShown() and r.Text:GetText() == text then r:Click() end end end
		w.moveTo(1429, 47.6, 37.6); stub.advance(1.05)
		local R = row(1)
		stub.RunScript(R, "OnEnter")
		local tip = GameTooltip.lines[#GameTooltip.lines]
		R:GetScript("OnClick")(R, "RightButton")
		local items = menu()
		pick("Show in quest log")
		local kept = E.GetWhileHere() ~= nil
		R:GetScript("OnClick")(R, "RightButton")
		pick("Not now"); stub.advance(0.6)
		emit({ tip = tip, items = items, opened = opened, kept = kept, gone = E.GetWhileHere() == nil, shown = H:IsShown() })
	"#,
	);
	assert_eq!(
		out[0],
		json!({
			"tip": "Right-click: show in quest log, or not now around here (twice: for the rest of this zone).",
			"items": ["Show in quest log", "Not now"],
			"opened": [7],
			"kept": true,
			"gone": true,
			"shown": false,
		})
	);
}

// #2545: a middle-click on the line opens the quest log at its quest and leaves the line and the arrow as they were;
// the tooltip names the middle and shift clicks before the right-click's line.
#[test]
fn a_middle_click_opens_the_quest_log_at_the_line_s_quest_2545() {
	let out = run(
		"",
		r#"
		local opened = {}
		local selected
		C_QuestLog.SetSelectedQuest = function(q) selected = q end
		C_Map.OpenWorldMap = function() opened[#opened + 1] = selected end
		w.moveTo(1429, 47.6, 37.6); stub.advance(1.05)
		local R = row(1)
		stub.RunScript(R, "OnEnter")
		local tip = GameTooltip.lines
		R:GetScript("OnClick")(R, "MiddleButton")
		emit({ tip = tip, opened = opened, kept = E.GetWhileHere() ~= nil, menu = HopHopQuestMenu and HopHopQuestMenu:IsShown() or false })
	"#,
	);
	assert_eq!(out[0]["opened"], json!([7]), "the quest log at the line's quest");
	assert_eq!(out[0]["kept"], true, "the line stays");
	assert_eq!(out[0]["menu"], false, "no menu");
	let tip: Vec<&str> = out[0]["tip"].as_array().unwrap().iter().map(|l| l.as_str().unwrap_or("")).collect();
	let middle = tip.iter().position(|l| *l == "Middle-click: show in quest log. Shift-click: link in chat.");
	let right = tip.iter().position(|l| l.starts_with("Right-click:"));
	assert!(middle.is_some() && middle < right, "{tip:?}");
}

// Fitz, 0.3.5: the line was an amber strip cut mid-word ("Collect Fungal Spores fr…"). It is its own section now: a
// panel in the player's accent, dulled into the window ground so the text still reads at 7:1, following an accent
// change live, with an "On the way" label ("While you're here" with the One On the way list switch off), then the suggestion as a goal row, its glyph, distance and close
// button on the first line; in a narrow window the text wraps onto another line and the panel grows, never cut.
// Since 0.3.8 the house look draws a raised card instead (ui-look-glow.rs); every other look keeps this panel, here
// Halo's.
#[test]
fn the_suggestion_is_a_goal_row_in_a_dulled_accent_panel_that_follows_the_accent_and_wraps_in_a_narrow_window_never_cut() {
	let out = run(
		"",
		r#"
		HopHopQuest.Set("ui.skin", "halo")
		w.moveTo(1429, 47.6, 37.6); stub.advance(1.1)
		local T = HopHopQuest.Theme
		local R = row(1)
		local function rgb(t) local r, g, b = t:GetVertexColor(); return { r, g, b } end
		local function cy(r) local _, _, _, _, y = r:GetPoint(1); return y end
		local function at(width)
			local h = GF.LayoutHere(width)
			return { h = h, lines = R.Text:GetNumLines(), cut = R.Text:IsTruncated(), text = plain(R.Text:GetText()) }
		end
		local function ground()
			local p = rgb(H.Panel)
			local r, g, b = T.AccentGround(GF.HERE_TINT)
			local br, bg, bb = T.Color("bg")
			return { panel = p, want = { r, g, b }, bg = { br, bg, bb }, contrast = T.Contrast({ T.Color("text") }, p) }
		end
		local own = ground()
		HopHopQuest.Set("ui.accent", { 0.2, 0.75, 0.3 })
		local green = ground()
		HopHopQuest.Set("ui.accent", { 1, 0.95, 0.6 })
		local pale = ground()
		-- The stub measures the colour codes as characters too: 600 holds the line on one.
		emit({ own = own, green = green, pale = pale, firstLine = { cy(R.Icon), cy(R.Close) }, wide = at(600), narrow = at(200) })"#,
	);
	let o = &out[0];
	for k in ["own", "green", "pale"] {
		let g = &o[k];
		assert_eq!(g["panel"], g["want"], "{k}: the panel is the accent dulled into the ground: {o}");
		assert_ne!(g["panel"], g["bg"], "{k}: tinted, not the plain ground");
		assert!(g["contrast"].as_f64().unwrap() >= 7.0, "{k}: the text reads at 7:1 on it: {o}");
	}
	assert_ne!(o["own"]["panel"], o["green"]["panel"], "a new accent repaints it live");
	assert_eq!(o["firstLine"][0], o["firstLine"][1], "the glyph and the close button share the first line");
	assert_eq!(o["wide"]["lines"], 1, "{o}");
	assert!(o["narrow"]["lines"].as_i64().unwrap() >= 2, "a narrow window wraps the text: {o}");
	for w in ["wide", "narrow"] {
		assert_eq!(o[w]["cut"], false, "{w}: never cut: {o}");
		assert_eq!(o[w]["text"], "Kill Kobold Vermin  8/10");
	}
	assert!(o["narrow"]["h"].as_f64().unwrap() > o["wide"]["h"].as_f64().unwrap(), "the panel grows with the text: {o}");
}

// Fitz, 0.3.5: in the transparent style the panel was a solid box over the world. There it is a light tint of
// the accent, well below opaque, its text outlined like the window's other text; back in the standard style it
// takes its dulled accent ground again. In every look but the house look (a light shade there, ui-look-glow.rs),
// here Halo.
#[test]
fn in_the_transparent_style_the_panel_is_a_light_accent_tint_with_outlined_text_not_an_opaque_box() {
	let out = run(
		"",
		r#"
		HopHopQuest.Set("ui.skin", "halo")
		w.moveTo(1429, 47.6, 37.6); stub.advance(1.1)
		local T = HopHopQuest.Theme
		local function paint() local r, g, b, a = H.Panel:GetVertexColor(); return { r, g, b, a } end
		local solid = paint()
		HopHopQuest.Set("ui.style", "transparent"); stub.advance(0.1)
		local clear, outlined = paint(), select(3, row(1).Text:GetFont())
		HopHopQuest.Set("ui.style", "standard"); stub.advance(0.1)
		local ar, ag, ab = T.Accent()
		emit({ solid = solid, clear = clear, accent = { ar, ag, ab }, outlined = outlined, back = paint(), shown = H:IsShown() })"#,
	);
	let o = &out[0];
	assert_eq!(o["shown"], true);
	let alpha = |k: &str| o[k][3].as_f64().unwrap();
	assert!(alpha("solid") > 0.8, "the standard style keeps its ground: {o}");
	assert!(alpha("clear") <= 0.25, "transparent: a light tint, well below opaque: {o}");
	for i in 0..3 {
		assert!((o["clear"][i].as_f64().unwrap() - o["accent"][i].as_f64().unwrap()).abs() < 1e-6, "the tint is the accent: {o}");
	}
	assert!(o["outlined"].as_str().unwrap().contains("OUTLINE"), "its text is outlined over the world: {o}");
	assert_eq!(o["back"], o["solid"], "back in the standard style it takes its ground again");
}

// Fitz, 0.3.5: several suggestions close by (Engine.GetWhileHereList) are rows of the one panel, under its one
// label, in the engine's order, each with its own distance and close button; a click on a row aims at that one, a
// right-click or its close button dismisses only that one, and the panel goes with the last.
#[test]
fn two_suggestions_are_two_rows_of_one_panel_each_aiming_and_dismissing_its_own() {
	let out = run_with(
		"",
		r#"HopHopQuest.Set("behavior.whileHereRadius", 150)"#,
		r#"
		w.moveTo(1429, 49.8, 36.0); stub.advance(1.1)
		local function rows()
			local out = {}
			for i, r in ipairs(H.Rows) do
				if r:IsShown() then
					local v = E.GetWhileHereList()[i]
					out[#out + 1] = { text = plain(r.Text:GetText()), sub = r.Sub:GetText(), dist = r.Dist:GetText(), step = v and v.step or false }
				end
			end
			return out
		end
		local labels = 0
		for _, region in ipairs({ H.Body:GetRegions() }) do
			if region.GetText and plain(region:GetText()):find("^On the way") then labels = labels + 1 end
		end
		local first = { rows = rows(), list = #E.GetWhileHereList(), labels = labels }
		local second = H.Rows[2]
		local aimAt = second.psView.step
		second:GetScript("OnClick")(second, "LeftButton"); stub.advance(0.2)
		local t = HopHopQuest.Nav.GetTarget()
		local aimed = t and t.stepIndex or false
		local one = H.Rows[1]
		local gone = one.psView.step
		one:GetScript("OnClick")(one, "RightButton"); stub.advance(0.6)
		local after = { rows = rows(), list = #E.GetWhileHereList(), shown = H:IsShown() }
		H.Rows[1].Close:Click(); stub.advance(0.6)
		emit({ first = first, aimAt = aimAt, aimed = aimed, gone = gone, after = after, last = { shown = H:IsShown(), list = #E.GetWhileHereList() } })"#,
	);
	let o = &out[0];
	assert_eq!(o["first"]["list"], 2, "the vermin and the candles are both in reach: {o}");
	assert_eq!(o["first"]["labels"], 1, "one label for the panel");
	let rows = o["first"]["rows"].as_array().unwrap();
	assert_eq!(rows.len(), 2, "{o}");
	let texts: Vec<&str> = rows.iter().map(|r| r["text"].as_str().unwrap()).collect();
	assert!(texts.contains(&"Kill Kobold Vermin  8/10") && texts.contains(&"Collect Large Candle  1/3"), "{texts:?}");
	for r in rows {
		assert!(r["dist"].as_str().unwrap().ends_with(" yd"), "each row has its own distance: {r}");
		// The One On the way list's words for how the route meets the line (Own.waySub).
		let sub = r["sub"].as_str().unwrap();
		assert!(["If passing", "Now", "Later"].iter().any(|w| sub.contains(w)), "{r}");
	}
	assert_eq!(o["aimed"], o["aimAt"], "a click on the second row aims at its step: {o}");
	let left = o["after"]["rows"].as_array().unwrap();
	assert_eq!((o["after"]["list"].as_i64(), left.len()), (Some(1), 1), "a right-click dismisses only its row: {o}");
	assert_ne!(left[0]["step"], o["gone"], "the other row stays: {o}");
	assert_eq!(o["after"]["shown"], true);
	assert_eq!(o["last"], json!({ "shown": false, "list": 0 }), "the last row's close button takes the panel with it");
}

// One objective several steps hold is one line (engine-while-here.rs): its row names the earliest of them
// (`firstStep`), the one the route reaches first, whichever copy it measures to (`step`).
#[test]
fn a_line_several_steps_hold_names_the_earliest_step() {
	let out = run(
		"",
		r#"
		local v = { step = 3, firstStep = 2, index = 1, here = "work", left = 2, yards = 60, later = true, appeared = 1 }
		for k, x in pairs(E.GetStepView(3).goals[1]) do if v[k] == nil then v[k] = x end end
		E.GetWhileHereList = function() return { v } end
		GF.HereChanged(); stub.advance(0.6)
		emit({ sub = row(1).Sub:GetText(), shown = H:IsShown() })
	"#,
	);
	assert_eq!(out[0], json!({ "sub": "Step 2, later in this guide", "shown": true }));
}

#[test]
fn reduced_motion_the_line_fades_in_without_sliding() {
	let out = run(
		r#"HopHopQuest.Set("ui.reduceMotion", true)"#,
		r#"
		w.moveTo(1429, 47.6, 37.6); stub.advance(0.55)
		emit({ H:IsShown(), HopHopQuest.Anim.IsRunning(H.Body, "offsetX"), HopHopQuest.Anim.IsRunning(H.Body, "alpha") })
	"#,
	);
	assert_eq!(out, vec![json!([true, false, true])]);
}

#[test]
fn with_the_window_hidden_one_small_toast_says_it_once() {
	let out = run(
		r#"HopHopQuest.Set("ui.shown", false)"#,
		r#"
		w.moveTo(1429, 47.6, 37.6); stub.advance(1.1)
		emit({ line = H:IsVisible(), toast = toast() })
		stub.advance(9)
		emit(toast())                                       -- it closes itself
		local t = HopHopQuestWhileHereToast
		w.moveTo(1429, 47.6, 45.1); stub.advance(1.1)        -- the line goes
		w.moveTo(1429, 47.6, 37.6); stub.advance(1.1)        -- and comes again: a new toast
		local again = toast()
		t:GetScript("OnClick")(t, "RightButton"); stub.advance(0.5)
		emit({ again = again, after = toast(), engine = E.GetWhileHere() == nil })
	"#,
	);
	// The house look's toast: the distance rides the header, the line under it.
	let said = "On the way  \u{b7}  50 yd / Kill Kobold Vermin, 2 more";
	assert_eq!(out[0], json!({ "line": false, "toast": said }));
	assert_eq!(out[1], json!(false));
	assert_eq!(out[2], json!({ "again": said, "after": false, "engine": true }));
}

// "Toast for a new suggestion" off (behavior.whileHereToast): with the window hidden no toast comes, and the line is
// still the Engine's (the window's panel lists it once the window is back); turned off while a toast shows, it goes.
#[test]
fn with_the_toast_turned_off_no_toast_comes_and_one_on_screen_goes() {
	let off = run(
		r#"HopHopQuest.Set("ui.shown", false); HopHopQuest.Set("behavior.whileHereToast", false)"#,
		r#"
		w.moveTo(1429, 47.6, 37.6); stub.advance(1.1)
		emit({ toast = toast(), line = E.GetWhileHere() ~= nil })
	"#,
	);
	assert_eq!(off[0], json!({ "toast": false, "line": true }));
	let going = run(
		r#"HopHopQuest.Set("ui.shown", false)"#,
		r#"
		w.moveTo(1429, 47.6, 37.6); stub.advance(1.1)
		local before = toast() ~= false
		HopHopQuest.Set("behavior.whileHereToast", false); stub.advance(0.1)
		emit({ before = before, after = toast() })
	"#,
	);
	assert_eq!(going[0], json!({ "before": true, "after": false }));
}

// Fitz, 0.3.5: in the compact window the panel did not show at all. It shows in every mode and style of the window,
// normal and compact, standard and transparent, growing down, growing up and with the bars at the bottom: two
// suggestions are two visible rows with their text, distance and close button, inside the window; compact drops
// the "Step N" line. With the window on screen no toast says them.
#[test]
fn two_suggestions_show_as_two_rows_in_every_window_mode_and_style() {
	let out = run_with(
		"",
		r#"HopHopQuest.Set("behavior.whileHereRadius", 150)"#,
		r#"
		local F = GF.frame
		local out = {}
		for _, compact in ipairs({ false, true }) do
			for _, style in ipairs({ "standard", "transparent" }) do
				for _, grow in ipairs({ "down", "up", "barsBottom" }) do
					HopHopQuest.Set("ui.compact", compact)
					HopHopQuest.Set("ui.style", style)
					HopHopQuest.Set("ui.growUp", grow ~= "down")
					HopHopQuest.Set("ui.barsBottom", grow == "barsBottom")
					w.moveTo(1429, 47.6, 45.1); stub.advance(1.1)
					w.moveTo(1429, 49.8, 36.0); stub.advance(1.1)
					local rows = {}
					for i, r in ipairs(H.Rows) do
						if r:IsVisible() then
							rows[#rows + 1] = { text = plain(r.Text:GetText()) ~= "", dist = r.Dist:IsVisible() and r.Dist:GetText() ~= "",
								close = r.Close:IsVisible(), step = r.Sub:IsVisible(), h = r:GetHeight() > 0 }
						end
					end
					local _, _, _, _, y = H:GetPoint(1)
					out[#out + 1] = { mode = (compact and "compact" or "normal") .. "/" .. style .. "/" .. grow, list = #E.GetWhileHereList(),
						panel = H:IsVisible() and H:GetHeight() > 0, inside = -y + H:GetHeight() <= F:GetHeight(), rows = rows, toast = toast() }
				end
			end
		end
		emit(out)"#,
	);
	let runs = out[0].as_array().unwrap();
	assert_eq!(runs.len(), 12);
	for r in runs {
		let mode = r["mode"].as_str().unwrap();
		assert_eq!(r["list"], 2, "{mode}: two suggestions in reach: {r}");
		assert_eq!(r["panel"], true, "{mode}: the panel shows: {r}");
		assert_eq!(r["inside"], true, "{mode}: inside the window: {r}");
		assert_eq!(r["toast"], false, "{mode}: the window shows them, no toast");
		let rows = r["rows"].as_array().unwrap();
		assert_eq!(rows.len(), 2, "{mode}: two visible rows: {r}");
		// The On the way list's line says what to do with the row (UI.WayLine), so the compact window keeps it too.
		for row in rows {
			assert_eq!(row, &json!({ "text": true, "dist": true, "close": true, "step": true, "h": true }), "{mode}: {r}");
		}
	}
}

// The minimap shows what the line points at: its mark and spawn area in the accent on both surfaces (its own
// layers), until a click hands it to the arrow's own layers.
#[test]
fn the_maps_and_the_minimap_show_its_mark_and_spawn_area_until_the_arrow_takes_it() {
	let out = run(
		"",
		r#"
		w.moveTo(1429, 52.0, 38.0); stub.advance(1.1)
		local v = E.GetWhileHere()
		local P = HopHopQuest.Pins
		local function n(name) local l = P.GetLayer(name); return l and #l or 0 end
		local function mm(name) return #P.GetMinimapFrames(name) + #P.GetMinimapHulls(name) + #P.GetMinimapAreas(name) end
		emit({ here = v and v.step or false, text = v and v.hereText or false, mark = n("nav.here"), areas = n("nav.hereAreas"),
			mmMark = mm("nav.here"), mmAreas = mm("nav.hereAreas") })
		row(1):GetScript("OnClick")(row(1), "LeftButton"); stub.advance(0.3)
		emit({ mark = n("nav.here"), areas = n("nav.hereAreas"), own = n("nav.areas") })
	"#,
	);
	assert_eq!(out[0]["here"], 3);
	assert_eq!(out[0]["text"], "Collect Large Candle, 2 more");
	assert_eq!(out[0]["mark"], 1, "its mark: {}", out[0]);
	assert!(out[0]["areas"].as_i64().unwrap() > 0, "its spawn area: {}", out[0]);
	assert_eq!(out[0]["mmMark"], 1, "the mark on the minimap: {}", out[0]);
	assert!(out[0]["mmAreas"].as_i64().unwrap() > 0, "the area on the minimap: {}", out[0]);
	assert_eq!(json!([out[1]["mark"], out[1]["areas"]]), json!([0, 0]), "clicked, the arrow's layers draw it: {}", out[1]);
	assert!(out[1]["own"].as_i64().unwrap() > 0, "clicked, it is the arrow's: {}", out[1]);
}

const PING: &str = r#"
local P, A = HopHopQuest.Pins, HopHopQuest.Anim
local function mm() return P.GetMinimapFrames("nav.here")[1] end
local function chimes()
	local n = 0
	for _, s in ipairs(stub.sounds) do if type(s) == "string" and s:find("while%-here%.ogg$") then n = n + 1 end end
	return n
end
local function rings(f)
	local n = 0
	for _, t in ipairs(f and f.pings or {}) do if t:IsShown() then n = n + 1 end end
	return n
end
"#;

// Fitz: a new line chimes once and its minimap mark pings (three rings over about 1.2 s), so the player looks;
// never again for the same line, every new line after 5 s chimes, none with the sound off.
#[test]
fn a_new_line_chimes_once_and_its_minimap_mark_pings_then_settles() {
	let out = run(
		"",
		&format!(
			"{PING}{}",
			r#"
		w.moveTo(1429, 47.6, 37.6); stub.advance(0.6)
		local f = mm()
		local early = { chimes = chimes(), pinging = f and f.pinging or false, value = f and A.IsRunning(f, "value") or false }
		stub.advance(0.3)
		early.rings = rings(f)
		emit(early)
		stub.advance(1.2)
		emit({ pinging = f.pinging, rings = rings(f), value = A.IsRunning(f, "value"), glow = f.glow and f.glow:IsShown() or false })
		w.progress(7, 1, 9); stub.advance(0.6)
		emit({ chimes = chimes(), pinging = mm().pinging })
		E.DismissWhileHere(); stub.advance(5); w.moveTo(1429, 52.0, 38.0); stub.advance(0.6)
		emit({ text = E.GetWhileHere().hereText, chimes = chimes(), pinging = mm().pinging })
		stub.advance(31); w.setZone("Westfall"); w.setZone("Elwynn Forest")   -- a new zone stay: the vermin may come back
		w.moveTo(1429, 47.6, 37.6); stub.advance(1.1)
		emit({ text = E.GetWhileHere().hereText, chimes = chimes() })
	"#
		),
	);
	assert_eq!(out[0], json!({ "chimes": 1, "pinging": true, "value": true, "rings": 2 }), "rings expand, staggered");
	assert_eq!(out[1], json!({ "pinging": false, "rings": 0, "value": false, "glow": true }), "it ends and the mark keeps its glow");
	assert_eq!(out[2], json!({ "chimes": 1, "pinging": false }), "the same line again: no chime, no ping");
	assert_eq!(out[3], json!({ "text": "Collect Large Candle, 2 more", "chimes": 2, "pinging": true }), "a new line 5 s on chimes and pings");
	assert_eq!(out[4], json!({ "text": "Kill Kobold Vermin, 1 more", "chimes": 3 }), "the vermin back in a new zone stay: a chime");
	let off = run(r#"HopHopQuest.Set("behavior.whileHereSound", false)"#, &format!("{PING}{}", r#"w.moveTo(1429, 47.6, 37.6); stub.advance(0.6); emit({ chimes(), mm().pinging })"#));
	assert_eq!(off, vec![json!([0, true])], "the sound off: the ping still plays");
}

// Fitz: the hooves were up and the spores appeared with no chime (one chime in 30 s was the rule). Each new line
// chimes, at least 5 s after the last, whatever else is up; two appearing in one poll chime once.
#[test]
fn a_second_line_appearing_while_one_is_up_chimes_two_at_once_chime_once() {
	let out = run_with(
		"",
		r#"HopHopQuest.Set("behavior.whileHereRadius", 120)"#,
		&format!(
			"{PING}{}",
			r#"
		w.moveTo(1429, 47.6, 37.6); stub.advance(0.6)        -- the vermin 50 yd, the candles 126
		local one = { n = #E.GetWhileHereList(), chimes = chimes() }
		stub.advance(10)
		w.moveTo(1429, 49.3, 35.1); stub.advance(0.6)        -- the candles 66 yd, the vermin still up
		emit({ one = one, two = { n = #E.GetWhileHereList(), chimes = chimes() } })
	"#
		),
	);
	assert_eq!(out[0], json!({ "one": { "n": 1, "chimes": 1 }, "two": { "n": 2, "chimes": 2 } }));
}

#[test]
fn reduced_motion_the_minimap_mark_flashes_once_instead_of_rings() {
	let out = run(
		r#"HopHopQuest.Set("ui.reduceMotion", true)"#,
		&format!(
			"{PING}{}",
			r#"
		w.moveTo(1429, 47.6, 37.6); stub.advance(0.6)
		local f = mm()
		emit({ rings(f), A.IsRunning(f, "value"), A.IsRunning(f.pings[1], "alpha") })
		stub.advance(0.6)
		emit({ rings(f), f.pinging })
	"#
		),
	);
	assert_eq!(out, vec![json!([1, false, true]), json!([0, false])]);
}

// Zoomed in, the line's place is past the minimap's rim: its mark sits on the rim with the edge pointer toward it,
// and the ping plays there.
#[test]
fn off_the_minimap_the_mark_pings_at_the_rim_with_its_edge_pointer() {
	let out = run_with(
		"stub.minimapZoom = 5",
		r#"HopHopQuest.Set("behavior.whileHereRadius", 120); stub.advance(0.6)"#,
		&format!(
			"{PING}{}",
			r#"
		w.moveTo(1429, 47.6, 40.1); stub.advance(0.6)
		local f = mm()
		emit({ here = E.GetWhileHere() and E.GetWhileHere().yards or false, clamped = f and f.clamped or false, pointer = f and f.edge:IsShown() or false, pinging = f and f.pinging or false })
	"#
		),
	);
	assert_eq!(out, vec![json!({ "here": 100, "clamped": true, "pointer": true, "pinging": true })]);
}

#[test]
fn the_options_sit_in_the_while_you_play_tab_on_by_default_the_radius_from_60_to_400_yards_and_the_sound() {
	let out = run_with(
		"",
		"",
		r#"
		HopHopQuest.UI.LoadOptions()
		local UI, O = HopHopQuest.UI, HopHopQuest.UI.Options
		UI.ShowOptions("guide")
		local c = O.Controls("guide", "While you play")
		local on, radius, turnins, sound = c["behavior.whileHere"], c["behavior.whileHereRadius"], c["behavior.whileHereTurnins"], c["behavior.whileHereSound"]
		local before = { on ~= nil, radius ~= nil, turnins ~= nil, sound ~= nil, HopHopQuest.Get("behavior.whileHere"), HopHopQuest.Get("behavior.whileHereRadius"),
			HopHopQuest.Get("behavior.whileHereTurnins"), HopHopQuest.Get("behavior.whileHereSound") }
		stub.RunScript(radius.Slider, "OnValueChanged", 398, true)
		local wide = HopHopQuest.Get("behavior.whileHereRadius")
		on:Click()
		emit({ before = before, wide = wide, off = HopHopQuest.Get("behavior.whileHere"), radiusEnabled = radius:IsEnabled(), turninsEnabled = turnins:IsEnabled(), soundEnabled = sound:IsEnabled() })
	"#,
	);
	assert_eq!(out[0]["before"], json!([true, true, true, true, true, 180, true, true]));
	assert_eq!(out[0]["wide"], 400, "the slider steps by 10 yards, up to 400");
	assert_eq!(out[0]["off"], false);
	assert_eq!(out[0]["radiusEnabled"], false, "its children grey out with it off");
	assert_eq!(out[0]["turninsEnabled"], false);
	assert_eq!(out[0]["soundEnabled"], false);
}

// "Hand-ins: how far out of your way", its own slider beside How close: 0 to 60 s in steps of 5, 20 by default,
// greyed out with hand-ins off.
#[test]
fn the_hand_ins_slider_sets_their_seconds_out_of_the_way_apart_from_how_close() {
	let out = run_with(
		"",
		"",
		r#"
		HopHopQuest.UI.LoadOptions()
		local UI, O = HopHopQuest.UI, HopHopQuest.UI.Options
		UI.ShowOptions("guide")
		local c = O.Controls("guide", "While you play")
		local turnins, seconds = c["behavior.whileHereTurnins"], c["behavior.whileHereTurninSeconds"]
		local before = { seconds ~= nil, HopHopQuest.Get("behavior.whileHereTurninSeconds"), seconds.Value:GetText(), seconds:IsEnabled() }
		stub.RunScript(seconds.Slider, "OnValueChanged", 58, true)
		local most = HopHopQuest.Get("behavior.whileHereTurninSeconds")
		turnins:Click()
		emit({ before = before, most = most, radius = HopHopQuest.Get("behavior.whileHereRadius"), off = seconds:IsEnabled() })
	"#,
	);
	assert_eq!(out[0]["before"], json!([true, 20, "20 s", true]));
	assert_eq!(out[0]["most"], 60, "the slider steps by 5 seconds, up to 60");
	assert_eq!(out[0]["radius"], 180, "How close stays its own");
	assert_eq!(out[0]["off"], false, "greyed out with hand-ins off");
}

// Fitz: the spores came back after a dismiss and nothing chimed: only the first row's change was heard. A line that
// comes back chimes and pings like a new one, whichever row it takes (30 s after the last chime at the earliest).
// Here at 120 yd the vermin (the first row) stay while the candles go past their clear distance and come back.
#[test]
fn a_line_that_comes_back_chimes_and_pings_whichever_row_it_takes() {
	let out = run_with(
		"",
		r#"HopHopQuest.Set("behavior.whileHereRadius", 120)"#,
		&format!(
			"{PING}{}",
			r#"
		local function pinging()
			for _, f in ipairs(P.GetMinimapFrames("nav.here")) do if f.pinging then return true end end
			return false
		end
		local function rows()
			local out = {}
			for _, v in ipairs(E.GetWhileHereList()) do out[#out + 1] = v.step .. ":" .. v.index end
			return table.concat(out, " ")
		end
		w.moveTo(1429, 49.3, 35.1); stub.advance(1.2)       -- the vermin 51 yd, the candles 66 (a poll apart: one walk check a poll)
		emit({ rows = rows(), chimes = chimes() })
		stub.advance(2)
		w.moveTo(1429, 44.0, 35.1); stub.advance(0.6)       -- the candles past 200 yd, the vermin in reach
		emit({ rows = rows(), chimes = chimes() })
		stub.advance(31)
		w.moveTo(1429, 49.3, 35.1); stub.advance(1.2)       -- back: the candles come again
		emit({ rows = rows(), chimes = chimes(), pinging = pinging() })
	"#
		),
	);
	assert_eq!(out[0], json!({ "rows": "2:1 3:1", "chimes": 1 }), "two lines within a second, one chime (30 s apart at most)");
	assert_eq!(out[1], json!({ "rows": "2:1", "chimes": 1 }));
	assert_eq!(out[2], json!({ "rows": "2:1 3:1", "chimes": 2, "pinging": true }), "the candles back in the second row: a chime and a ping");
}

// Fitz: Dynamic Questing never shows on a flight. On a taxi over the vermin with one's nameplate in sight: no row, no
// chime, no mark. Landed in reach, it shows once, chiming. Taking off again hides it (it waits, not expired, not
// left); landed back there after five minutes it shows again as it was, with no second chime and no ping.
#[test]
fn on_a_flight_nothing_shows_and_a_line_from_before_takeoff_comes_back_quietly() {
	let out = run(
		"",
		&format!(
			"{PING}{}",
			r#"
		local function rows()
			local out = {}
			for _, v in ipairs(E.GetWhileHereList()) do out[#out + 1] = v.step .. ":" .. v.index end
			return table.concat(out, " ")
		end
		local function marks() return #P.GetMinimapFrames("nav.here") end
		local function pinging()
			for _, f in ipairs(P.GetMinimapFrames("nav.here")) do if f.pinging then return true end end
			return false
		end
		w.onTaxi = true
		w.moveTo(1429, 47.6, 37.6)
		w.units.nameplate2 = "Creature-0-1-0-1-6-0000BEEF"; stub.fire("NAME_PLATE_UNIT_ADDED", "nameplate2")
		stub.advance(1.1)
		emit({ rows = rows(), chimes = chimes(), marks = marks(), toast = toast() })
		w.onTaxi = false; stub.advance(0.6)
		emit({ rows = rows(), chimes = chimes() })
		stub.advance(2)
		w.onTaxi = true; stub.advance(0.6)
		emit({ rows = rows(), marks = marks() })
		stub.advance(300)
		w.onTaxi = false; stub.advance(0.6)
		emit({ rows = rows(), chimes = chimes(), pinging = pinging() })
	"#
		),
	);
	assert_eq!(out[0], json!({ "rows": "", "chimes": 0, "marks": 0, "toast": false }), "on the taxi: nothing");
	assert_eq!(out[1], json!({ "rows": "2:1", "chimes": 1 }), "landed in reach: once, with a chime");
	assert_eq!(out[2], json!({ "rows": "", "marks": 0 }), "flying again: hidden");
	assert_eq!(out[3], json!({ "rows": "2:1", "chimes": 1, "pinging": false }), "landed after five minutes: back, quietly");
}

// A line that changes in place (its count), a second row that still fits the panel's height, or a
// WHILE_HERE_CHANGED with the same lines, lays out only the panel and repaints the strings' shades: the window's
// other parts stand where they were. The panel going lays out the window: "Then:" moves up.
#[test]
fn a_line_changing_at_the_same_height_lays_out_only_its_panel_and_the_panel_going_lays_out_the_window() {
	let out = run_with(
		"",
		r#"HopHopQuest.Set("behavior.whileHereRadius", 150)"#,
		r#"
		w.moveTo(1429, 47.6, 37.6); stub.advance(1.1)
		local layouts, shades = 0, 0
		local lay, paint = GF.Layout, GF.PaintShades
		GF.Layout = function(...) layouts = layouts + 1; return lay(...) end
		GF.PaintShades = function(...) shades = shades + 1; return paint(...) end
		local before = line()
		local height = H:GetHeight()
		HopHopQuest.Fire("WHILE_HERE_CHANGED")
		local same = { line = line(), layouts = layouts, shades = shades, height = H:GetHeight() }
		w.progress(7, 1, 9); stub.advance(0.6)
		local counted = line()
		layouts = 0
		w.moveTo(1429, 49.8, 36.0); stub.advance(1.1)
		local two = { rows = H.Rows[2] and H.Rows[2]:IsShown() or false, height = H:GetHeight(), after = line().after }
		layouts = 0
		w.moveTo(1429, 47.6, 70.0); stub.advance(1.1)
		local gone = { shown = H:IsShown(), layouts = layouts, after = line().after }
		emit({ before = before, height = height, same = same, counted = counted, two = two, gone = gone })"#,
	);
	let o = &out[0];
	assert_eq!(o["same"]["line"], o["before"], "the same lines: the panel and \"Then:\" as they were: {o}");
	assert_eq!(o["same"]["layouts"], 0, "only the panel laid out: {o}");
	assert_eq!(o["same"]["shades"], 1, "the shades repainted once: {o}");
	assert_eq!(o["same"]["height"], o["height"]);
	assert_eq!(o["counted"]["text"], "Kill Kobold Vermin  9/10", "the count changes in place: {o}");
	assert_eq!(o["counted"]["after"], o["before"]["after"], "\"Then:\" where it was: {o}");
	assert_eq!(o["two"]["rows"], true, "{o}");
	assert_eq!(o["two"]["height"], o["height"], "two rows fit the panel's height: {o}");
	assert_eq!(o["two"]["after"], o["before"]["after"], "\"Then:\" where it was: {o}");
	assert_eq!(o["gone"]["shown"], false, "{o}");
	assert!(o["gone"]["layouts"].as_i64().unwrap() >= 1, "the panel going lays out the window: {o}");
	assert!(o["gone"]["after"].as_f64().unwrap() > o["before"]["after"].as_f64().unwrap(), "\"Then:\" moved up into the gap: {o}");
}

// A gathering spot line (Core/Gather.lua, behavior.whileHereGather) while the minimap tracks herbs: its row wears the
// "Tracking is on" chip under its step line and grows by the chip and its gap; with the tracking off the chip goes
// and the row is as tall as without it. A click leads the arrow to the spot, labelled as the line reads.
#[test]
fn a_gathering_spot_row_wears_the_tracking_chip_while_the_minimap_tracks_herbs_and_a_click_leads_the_arrow_to_the_spot() {
	let out = run(
		"",
		r#"
		local tracking = true
		C_Minimap = C_Minimap or {}
		C_Minimap.GetNumTrackingTypes = function() return 1 end
		C_Minimap.GetTrackingInfo = function() return { name = "Find Herbs", active = tracking, spellID = 2383 } end
		local B = "0123456789ABCDEFGHIJKLMNOPQRSTUVWYabcdefghijklmnopqrstuvwy+/"
		local function enc(v)
			local n = math.floor(v / 100 * 3599 + 0.5)
			local a, b = math.floor(n / 60), n % 60
			return B:sub(a + 1, a + 1) .. B:sub(b + 1, b + 1)
		end
		HopHopQuest.MapFrames.era[1429] = { c = 0, left = 1500, right = -1500, top = 500, bottom = -1500 }
		-- Peacebloom (Herbalism 1) 20 yd north of the player.
		HopHopQuest.Gather.Register({ kinds = { { "Peacebloom", 182, 1, 1618 } }, maps = { [1429] = "e;1:" .. enc(47.6) .. enc(69.0) } })
		w.learnSkill(182, "Herbalism", 1, 75)
		HopHopQuest.Set("behavior.whileHereGather", true); stub.advance(1.1)
		local R = row(1)
		local function state()
			local c = R and R.psChip
			return { text = R and plain(R.Text:GetText()) or false, chip = c ~= nil and c:IsShown() and c.Text:GetText() or false, h = R and R:GetHeight() or false }
		end
		local on = state()
		tracking = false
		stub.fire("MINIMAP_UPDATE_TRACKING"); stub.advance(0.3)
		local off = state()
		R:GetScript("OnClick")(R, "LeftButton"); stub.advance(0.2)
		local t = HopHopQuest.Nav.GetTarget()
		local function r1(v) return math.floor(v * 10 + 0.5) / 10 end
		emit({ on = on, off = off, target = t and { t.stepIndex, t.goalIndex, t.map, r1(t.x), r1(t.y), t.label } or false })
	"#,
	);
	let r = &out[0];
	assert_eq!(r["on"]["text"], "Peacebloom can grow here");
	assert_eq!(r["on"]["chip"], "Tracking is on", "the chip while the minimap tracks herbs: {r}");
	assert_eq!(r["off"]["chip"], false, "no chip with the tracking off: {r}");
	assert_eq!(r["on"]["h"].as_f64().unwrap() - r["off"]["h"].as_f64().unwrap(), 24.0, "the row grows by the chip and its gap: {r}");
	assert_eq!(r["target"], json!([-3, 1, 1429, 47.6, 69, "Peacebloom can grow here"]), "a click leads the arrow to the spot");
}

// Hands off with Autopilot (Core/Hands.lua): the lines the arrow takes by itself (objectives, hand-ins, pick-ups) are
// not in the list while Autopilot is on. The panel, the toast and the maps read the list; the arrow's planner keeps
// its own.
#[test]
fn with_autopilot_hands_off_the_route_lines_are_not_asked_about_and_otherwise_they_are() {
	let out = run_with(
		"",
		"",
		r#"
		-- The maintainer's panel (the One On the way list switch off). With the list on: engine-live-detour.rs and the tests at the end of this file.
		HopHopQuest.Set("fork.onTheWayList", false)
		w.moveTo(1429, 49.8, 36.0)
		HopHopQuest.Set("behavior.whileHereRadius", 150); stub.advance(1.1)
		local function now() return { list = #E.GetWhileHereList(), panel = H:IsShown(), candidates = #E.GetWhileHereCandidates() } end
		-- Autopilot's other levers (the step reorder) move the live step in this small world: the mode is stood in by
		-- its answer alone, which is all Core/Hands.lua reads.
		local on = false
		HopHopQuest.FastestXP.On = function() return on end
		HopHopQuest.Set("behavior.whileHereAim", true); stub.advance(1.1)
		local plain_ = now()
		on = true; HopHopQuest.Fire("SETTING_CHANGED", "behavior.fastestXp"); stub.advance(1.1)
		local hands = now()
		HopHopQuest.Set("behavior.whileHereAim", false); stub.advance(1.1)
		local noAim = now()
		HopHopQuest.Set("behavior.whileHereAim", true); on = false; HopHopQuest.Fire("SETTING_CHANGED", "behavior.fastestXp"); stub.advance(1.1)
		local manual = now()
		emit({ plain = plain_, hands = hands, noAim = noAim, manual = manual })"#,
	);
	let o = &out[0];
	assert_eq!(o["plain"]["list"], 2, "the vermin and the candles are in reach: {o}");
	assert_eq!(o["hands"]["list"], 0, "Autopilot on: the route decides, no row asks: {o}");
	assert_eq!(o["hands"]["panel"], false, "no panel: {o}");
	assert!(o["hands"]["candidates"].as_i64().unwrap() >= 2, "the arrow's planner still weighs the lines: {o}");
	assert_eq!(o["noAim"]["list"], 2, "with Take nearby objectives off nothing takes them, so they show: {o}");
	assert_eq!(o["manual"]["list"], 2, "Autopilot off: the hints as before: {o}");
}

// Hands off hides the route lines only where the arrow takes them: a leveling guide. In a Class, profession or
// dungeon guide nothing takes the lines, so the rows stay.
#[test]
fn with_autopilot_hands_off_a_guide_the_arrow_does_not_lead_by_lines_keeps_its_rows() {
	let out = run_with(
		"",
		"",
		r#"
		-- The maintainer's panel (the One On the way list switch off). With the list on: engine-live-detour.rs and the tests at the end of this file.
		HopHopQuest.Set("fork.onTheWayList", false)
		w.moveTo(1429, 49.8, 36.0)
		HopHopQuest.Set("behavior.whileHereRadius", 150); stub.advance(1.1)
		HopHopQuest.FastestXP.On = function() return true end
		HopHopQuest.Set("behavior.whileHereAim", true); stub.advance(1.1)
		local leveling = #E.GetWhileHereList()
		local real = E.IsLeveling
		E.IsLeveling = function() return false end
		HopHopQuest.Fire("SETTING_CHANGED", "behavior.fastestXp"); stub.advance(1.1)
		local other = #E.GetWhileHereList()
		E.IsLeveling = real
		emit({ leveling = leveling, other = other })"#,
	);
	let o = &out[0];
	assert_eq!(o["leveling"], 0, "a leveling guide under Autopilot: the route decides: {o}");
	assert_eq!(o["other"], 2, "a guide the arrow does not lead by lines: the rows stay: {o}");
}

// A click or a dismiss on a row means the row's line, whichever lines are hidden before it. The test hides the vermin
// (the first line by distance) by hand, as Autopilot would hide a kind.
#[test]
fn a_click_on_a_row_means_its_line_when_an_earlier_line_is_hidden() {
	let out = run_with(
		"",
		r#"HopHopQuest.Set("behavior.whileHereRadius", 150)"#,
		r#"
		-- The maintainer's panel (the One On the way list switch off). With the list on: engine-live-detour.rs and the tests at the end of this file.
		HopHopQuest.Set("fork.onTheWayList", false)
		w.moveTo(1429, 49.8, 36.0); stub.advance(1.1)
		local all = E.GetWhileHereList()
		local steps = {}
		for i, v in ipairs(all) do steps[i] = v.step end
		HopHopQuest.Hands.HidesLine = function(_, e) return e ~= nil and e.goal.quest == 7 end
		local shown = E.GetWhileHereList()
		local only = { n = #shown, step = shown[1] and shown[1].step or false, first = steps[1], second = steps[2] }
		E.AimWhileHere(1); stub.advance(0.2)
		local t = HopHopQuest.Nav.GetTarget()
		only.aimed = t and t.stepIndex or false
		E.DismissWhileHere(1); stub.advance(0.6)
		HopHopQuest.Hands.HidesLine = function() return false end
		local left = E.GetWhileHereList()
		only.left = #left
		only.leftStep = left[1] and left[1].step or false
		emit(only)"#,
	);
	let o = &out[0];
	assert_eq!(o["n"], 1, "{o}");
	assert_eq!(o["step"], o["second"], "the candles are the one row left: {o}");
	assert_eq!(o["aimed"], o["second"], "a click on row 1 aims at the candles, not the hidden vermin: {o}");
	assert_eq!(o["left"], 1, "a dismiss on row 1 mutes the candles only: {o}");
	assert_eq!(o["leftStep"], o["first"], "the vermin stay: {o}");
}

// The hidden lines are the rows' only. The quest item button, the log read and the target button follow the line the
// arrow took, so the first line and the full list still hold it while Autopilot's hands off hides the rows.
#[test]
fn with_autopilot_hands_off_the_first_line_and_the_full_list_still_hold_the_lines_the_arrow_took() {
	let out = run_with(
		"",
		"",
		r#"
		-- The maintainer's panel (the One On the way list switch off). With the list on: engine-live-detour.rs and the tests at the end of this file.
		HopHopQuest.Set("fork.onTheWayList", false)
		w.moveTo(1429, 49.8, 36.0)
		HopHopQuest.Set("behavior.whileHereRadius", 150); stub.advance(1.1)
		local on = false
		HopHopQuest.FastestXP.On = function() return on end
		HopHopQuest.Set("behavior.whileHereAim", true); stub.advance(1.1)
		on = true; HopHopQuest.Fire("SETTING_CHANGED", "behavior.fastestXp"); stub.advance(1.1)
		local first = E.GetWhileHere()
		local all = E.GetWhileHereList(true)
		emit({ rows = #E.GetWhileHereList(), first = first ~= nil, quest = first and first.quest or false, all = #all })"#,
	);
	let o = &out[0];
	assert_eq!(o["rows"], 0, "no row asks: {o}");
	assert_eq!(o["first"], true, "the first line is still there: {o}");
	assert_eq!(o["all"], 2, "the full list keeps both lines: {o}");
}

// The One On the way list (on by default): the rows read in walking order, so a row's place is not the line's place
// among the lines shown. A click or a dismiss on a row means that row's line (Own.handsAt), and each row's line under
// it says how the route meets it.
#[test]
fn on_the_way_list_a_click_and_a_dismiss_on_a_row_mean_its_own_line() {
	let out = run_with(
		"",
		r#"HopHopQuest.Set("behavior.whileHereRadius", 150)"#,
		r#"
		w.moveTo(1429, 49.8, 36.0); stub.advance(1.1)
		local list = E.GetWhileHereList()
		local rows, aimed = {}, {}
		for i, v in ipairs(list) do
			rows[i] = { step = v.step, sub = row(i).Sub:GetText(), shown = row(i):IsShown() }
			local r = row(i)
			r:GetScript("OnClick")(r, "LeftButton"); stub.advance(0.2)
			local t = HopHopQuest.Nav.GetTarget()
			aimed[i] = t and t.stepIndex or false
		end
		local last = list[#list].step
		local r = row(#list)
		r.Close:Click(); stub.advance(0.6)
		local left = {}
		for i, v in ipairs(E.GetWhileHereList()) do left[i] = v.step end
		emit({ label = plain(H.Label:GetText()), rows = rows, aimed = aimed, gone = last, left = left })"#,
	);
	let o = &out[0];
	assert!(o["label"].as_str().unwrap().starts_with("On the way"), "the panel's own label, then the goal it is on the way to: {o}");
	let rows = o["rows"].as_array().unwrap();
	assert_eq!(rows.len(), 2, "the vermin and the candles: {o}");
	for (i, r) in rows.iter().enumerate() {
		assert_eq!(r["shown"], true, "{o}");
		assert_eq!(o["aimed"][i], r["step"], "a click on row {} aims at its own line: {o}", i + 1);
		let sub = r["sub"].as_str().unwrap();
		assert!(["If passing", "Now", "Later"].iter().any(|w| sub.contains(w)), "{o}");
	}
	let left = o["left"].as_array().unwrap();
	assert_eq!(left.len(), 1, "a dismiss takes one row: {o}");
	assert_ne!(left[0], o["gone"], "the close on the last row takes its own line: {o}");
}
