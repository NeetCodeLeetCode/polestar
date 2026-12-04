//! The On the way colour never wears the route's colour (addon/Polestar/Theme/Theme.lua, Theme.DetourFor; the user's
//! rule of 2026-12-03: the route colour is the main route, the On the way colour is On the way work). It is pink where
//! pink is at least Theme.DETOUR_CHOOSE degrees of hue from the route colour, else cyan. A route colour near the pink
//! would make an On the way area look like the guide's goal, which is the report that started the rule. Every scheme,
//! every skin, every Lanterns mood, every class colour as the accent and several pinks of the player's own keep the
//! `detour` token well apart from the arrow's colour.

use forge_addontest::{emitted, Addon, RunAddon};
use serde_json::{json, Value};

const MIN_DEGREES: f64 = 55.0;

const HELPERS: &str = r#"
local T = Polestar.Theme
-- One case: what the pink and the route colour are, and the hue gap between them.
local function case(label)
	local pink, route = { T.Color("detour") }, { T.Color("arrow") }
	return { at = label, gap = T.HueGap(pink, route) or false, pink = pink, faction = { T.Color("faction") },
		contrast = T.Contrast(pink, { T.Color("bg") }) }
end
"#;

fn run(script: &str) -> Vec<Value> {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: "stub.world.race, stub.world.raceName, stub.world.class, stub.world.className, stub.world.faction = 'Human', 'Human', 'HUNTER', 'Hunter', 'Alliance'\nstub.world.level = 18".into(),
		addons: vec![Addon::name("Polestar"), Addon::name("Polestar_Skins")],
		login: true,
		script: format!("{HELPERS}\n{script}"),
		..Default::default()
	})
}

fn assert_apart(cases: &[Value]) {
	assert!(!cases.is_empty());
	for c in cases {
		assert!(c["contrast"].as_f64().unwrap() >= 4.5, "{}: the colour needs 4.5:1 on the ground: {c}", c["at"]);
		if let Some(gap) = c["gap"].as_f64() {
			assert!(gap.abs() >= MIN_DEGREES, "{}: the pink is only {gap:.0} degrees from the route colour: {c}", c["at"]);
		}
	}
}

// Every skin and every variant of it (the Lanterns moods among them), and every scheme.
#[test]
fn every_skin_mood_and_scheme_keeps_the_pink_apart_from_the_route_colour() {
	let out = run(r#"
local cases = {}
for _, s in ipairs(T.SchemeChoices()) do
	Polestar.Set("ui.scheme", s.value); stub.advance(0.5)
	cases[#cases + 1] = case("scheme " .. tostring(s.value))
end
for _, s in ipairs(T.SkinChoices()) do
	local variants = T.SkinVariants(s.value)
	local runs = variants and #variants > 0 and variants or { false }
	for _, v in ipairs(runs) do
		if v then Polestar.Set("ui.skinVariants." .. s.value, v.id) end
		Polestar.Set("ui.skin", s.value); stub.advance(0.5)
		cases[#cases + 1] = case("skin " .. tostring(s.value) .. " " .. tostring(v and v.id or ""))
	end
end
emit(cases)"#);
	let cases = out[0].as_array().unwrap();
	assert!(cases.len() >= 20, "schemes, skins and moods all visited: {}", cases.len());
	assert!(cases.iter().any(|c| c["at"].as_str().unwrap().starts_with("skin lanterns duskrose")), "Dusk Rose was visited");
	assert_apart(cases);
	let rose = cases.iter().find(|c| c["at"].as_str().unwrap().starts_with("skin lanterns duskrose")).unwrap();
	let umbra = cases.iter().find(|c| c["at"].as_str().unwrap().starts_with("skin umbra")).unwrap();
	assert_ne!(umbra["pink"], umbra["faction"], "Umbra's muted pink is lifted to the chroma floor: {umbra}");
	assert_ne!(rose["pink"], rose["faction"], "Dusk Rose's pink accent moved the On the way pink away: {rose}");
}

// A class colour as the accent (the Paladin's is pink) and a pink arrow colour of the player's own.
#[test]
fn a_class_colour_or_a_pink_the_player_picked_keeps_the_pink_apart() {
	let out = run(r#"
local cases = {}
for _, file in ipairs({ "WARRIOR", "PALADIN", "HUNTER", "ROGUE", "PRIEST", "SHAMAN", "MAGE", "WARLOCK", "DRUID" }) do
	local r, g, b = T.ClassColor(file)
	Polestar.Set("ui.accent", { r, g, b }); stub.advance(0.5)
	cases[#cases + 1] = case("class accent " .. file)
end
Polestar.Set("ui.accent", false); stub.advance(0.5)
for i, c in ipairs({ { 0.96, 0.55, 0.73 }, { 1, 0.4, 0.7 }, { 0.9, 0.3, 0.6 }, { 0.8, 0.2, 0.9 } }) do
	Polestar.Set("nav.arrowColor", c); stub.advance(0.5)
	cases[#cases + 1] = case("own arrow colour " .. i)
end
Polestar.Set("nav.arrowColor", false); stub.advance(0.5)
cases[#cases + 1] = case("default")
emit(cases)"#);
	let cases = out[0].as_array().unwrap();
	assert_apart(cases);
	let by = |at: &str| cases.iter().find(|c| c["at"] == at).unwrap();
	assert_ne!(by("class accent PALADIN")["pink"], by("class accent PALADIN")["faction"], "the Paladin's pink accent moved the pink: {cases:?}");
	let paladin = by("class accent PALADIN")["pink"].as_array().unwrap();
	assert!(paladin[2].as_f64().unwrap() > paladin[0].as_f64().unwrap(), "cyan against the pink Paladin accent: {paladin:?}");
	assert_eq!(by("class accent HUNTER")["pink"], by("class accent HUNTER")["faction"], "a green accent leaves the house pink alone");
	assert_eq!(by("default")["pink"], by("default")["faction"], "and so does the gold default");
}

// The rule itself: far apart is left alone, near turns to cyan (a hue well away from the pink), a colour with no hue is
// never near.
#[test]
fn the_rule_turns_a_near_pink_to_cyan_and_leaves_the_rest() {
	let out = run(r#"
local pink = { 0.97, 0.6, 0.79, 1 }
local same = function(a, b) return math.abs(a[1] - b[1]) + math.abs(a[2] - b[2]) + math.abs(a[3] - b[3]) < 1e-6 end
local gold, grey, rose = { 0.9, 0.73, 0.4 }, { 0.5, 0.5, 0.5 }, { 1, 0.48, 0.66 }
local moved = T.DetourFor(pink, rose)
emit({ gold = same(T.DetourFor(pink, gold), pink), grey = same(T.DetourFor(pink, grey), pink),
	movedAway = not same(moved, pink), fromRose = math.abs(T.HueGap(moved, rose)), fromPink = math.abs(T.HueGap(moved, pink)),
	alpha = moved[4] })"#);
	assert_eq!(out[0]["gold"], true);
	assert_eq!(out[0]["grey"], true);
	assert_eq!(out[0]["movedAway"], true);
	assert!(out[0]["fromRose"].as_f64().unwrap() >= MIN_DEGREES, "{out:?}");
	assert!(out[0]["fromPink"].as_f64().unwrap() >= 100.0, "cyan, not a nudge of the pink: {out:?}");
	assert_eq!(out[0]["alpha"], json!(1));
}

// The colour pops on whatever ground it meets: a light, a mid-grey and a dark ground all get 4.5:1 (the grounds of the
// themes are dark but Vellum's, and a player's own window colour keeps the scheme's lightness), and a muted pink is
// lifted to the chroma floor.
#[test]
fn the_colour_is_moved_in_lightness_until_it_pops_on_the_ground() {
	let out = run(r#"
local pink, route = { 0.97, 0.6, 0.79, 1 }, { 0.9, 0.73, 0.4 }
local cases = {}
for i, ground in ipairs({ { 0.96, 0.96, 0.92 }, { 0.55, 0.55, 0.55 }, { 0.3, 0.3, 0.35 }, { 0.02, 0.02, 0.04 } }) do
	local c = T.DetourFor(pink, route, ground)
	cases[i] = { contrast = T.Contrast(c, ground), gap = T.HueGap(c, route) }
end
local muted = T.DetourFor({ 0.89, 0.65, 0.78, 1 }, route, { 0.02, 0.02, 0.04 })
emit({ cases = cases, mutedLifted = muted[1] ~= 0.89 })"#);
	for c in out[0]["cases"].as_array().unwrap() {
		assert!(c["contrast"].as_f64().unwrap() >= 4.5, "{c}");
		assert!(c["gap"].as_f64().unwrap().abs() >= MIN_DEGREES, "{c}");
	}
	assert_eq!(out[0]["mutedLifted"], true);
}
