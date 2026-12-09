//! The layout page of Install (addon/HopHopQuest/UI/WelcomeLayout.lua, fork switch fork.setupPage): "Pick a window layout",
//! one card per layout (Standard first, the default, then each layout an addon brings), each the real guide window drawn
//! in that layout with its On the way block filled, and one line on the player it fits. It comes after the mode pages,
//! only in the full Install and only while a layout besides HopHopQuest's own is installed. One click writes ui.layout
//! through Theme.SetLayout; right-click puts Standard back; the look page's own layout group leaves its list out.

use forge_addontest::{emitted, lua_string, Addon, RunAddon};
use serde_json::{json, Value};

const ALL: [&str; 11] = [
	"Core/Core.xml",
	"Theme/Theme.xml",
	"Nav/Nav.xml",
	"Quests/Quests.xml",
	"Gear/Gear.xml",
	"Maps/Maps.xml",
	"QoL/QoL.xml",
	"Lookup/Lookup.xml",
	"Dungeons/Dungeons.xml",
	"UI/UI.xml",
	"Rares/Rares.xml",
];

const HEAD: &str = r#"local savedSeen = HopHopQuestDB and HopHopQuestDB.welcomeSeen
local savedChar = HopHopQuestCharDB and HopHopQuestCharDB.welcomeSeen
uistub.install()
HopHopQuest.DB().welcomeSeen = savedSeen
HopHopQuest.CharState().welcomeSeen = savedChar"#;

const TAIL: &str = r#"stub.login()
local Wel = HopHopQuest.UI.Welcome
local WL = HopHopQuest.UI.WelcomeLayout
local T = HopHopQuest.Theme
function key() return (Wel.Page()) end
-- The keys of the pages Install lists now, in order.
function keys()
	local out = {}
	for _, pg in ipairs(Wel.Kit.Pages) do
		if pg.shown == nil or pg.shown() then out[#out + 1] = pg.key end
	end
	return table.concat(out, ",")
end
function names()
	local out = {}
	for _, c in ipairs(WL.Cards()) do out[#out + 1] = c.Name:GetText() end
	return out
end
function picked()
	for _, c in ipairs(WL.Cards()) do if c.psSelected then return c.Name:GetText() end end
	return false
end
function card(name)
	for _, c in ipairs(WL.Cards()) do if c.Name:GetText() == name then return c end end
end"#;

// HopHopQuest alone: no layout installed.
fn run_plain(script: &str) -> Value {
	emitted(&RunAddon { stubs: vec!["stub_ui.lua"], addons: vec![Addon::files("HopHopQuest", &ALL)], script: format!("HopHopQuest.UI.LoadOptions()\n{HEAD}\n{TAIL}\n{script}"), ..Default::default() })
		.remove(0)
}

// Atlas installed as the release ships it: our skins' folder, load on demand, named in its TOC (as settings-essentials.rs).
fn run_with_atlas(script: &str) -> Value {
	let files = forge_addontest::run::toc_files("HopHopQuest_Skins").unwrap().iter().map(|f| lua_string(&f.display().to_string())).collect::<Vec<_>>().join(", ");
	let toc = std::fs::read_to_string(forge_addontest::run::addons_dir().join("HopHopQuest_Skins/HopHopQuest_Skins.toc")).unwrap();
	let meta: Vec<String> = toc
		.lines()
		.filter_map(|l| l.strip_prefix("## ")?.split_once(':'))
		.filter(|(k, _)| k.starts_with("X-HopHopQuest-"))
		.map(|(k, v)| format!("[{}] = {}", lua_string(k.trim()), lua_string(v.trim())))
		.collect();
	let before = format!(
		r#"
stub.addons = {{
	{{ name = "HopHopQuest" }},
	{{ name = "HopHopQuest_Skins", title = "HopHopQuest Skins", notes = "HopHopQuest's skins and the Atlas layout.", demand = true }},
}}
stub.addonMeta["HopHopQuest_Skins"] = {{ {} }}
stub.packs.HopHopQuest_Skins = {{ {files} }}"#,
		meta.join(", ")
	);
	emitted(&RunAddon {
		stubs: vec!["stub_ui.lua", "stub_packs.lua"],
		before,
		addons: vec![Addon::files("HopHopQuest", &ALL)],
		script: format!("HopHopQuest.UI.LoadOptions()\n{HEAD}\n{TAIL}\n{script}"),
		..Default::default()
	})
	.remove(0)
}

#[test]
fn without_a_layout_installed_install_has_no_layout_page_and_the_look_page_keeps_nothing_to_choose() {
	let out = run_plain(
		r#"
		stub.advance(3)
		emit({ keys = keys(), owns = WL.Owns() })"#,
	);
	assert_eq!(out["owns"], false);
	assert!(!out["keys"].as_str().unwrap().contains("layout"), "nothing to choose: {out}");
}

#[test]
fn with_atlas_installed_the_page_comes_after_the_mode_page_with_standard_first_and_in_use() {
	let out = run_with_atlas(
		r#"
		stub.advance(3)
		local r = { keys = keys(), owns = WL.Owns() }
		HopHopQuestWelcome.Next:Click() -- setup
		HopHopQuestWelcome.Next:Click() -- layout
		r.page = key()
		r.title = select(4, Wel.Page())
		r.names = names()
		r.picked = picked()
		r.choice = WL.Choice()
		r.lines = {}
		for _, c in ipairs(WL.Cards()) do r.lines[#r.lines + 1] = c.Desc:GetText() end
		emit(r)"#,
	);
	assert_eq!(out["keys"].as_str().unwrap().split(',').take(3).collect::<Vec<_>>(), ["welcome", "setup", "layout"], "after the mode page: {out}");
	assert_eq!(out["owns"], true);
	assert_eq!(out["page"], "layout");
	assert_eq!(out["title"], "Pick a window layout");
	assert_eq!(out["names"], json!(["Standard (default)", "Atlas (Beta)"]));
	assert_eq!(out["picked"], "Standard (default)");
	assert_eq!(out["choice"], false);
	assert_eq!(
		out["lines"],
		json!([
			"Fits most players. The step and its goals come first. The On the way block sits below them.",
			"Fits players who plan their route. The On the way card sits on top. A compact guide sits below it."
		])
	);
}

#[test]
fn a_click_writes_the_layout_through_theme_set_layout_and_right_click_puts_standard_back() {
	let out = run_with_atlas(
		r#"
		stub.advance(3)
		HopHopQuestWelcome.Next:Click()
		HopHopQuestWelcome.Next:Click()
		local r = {}
		card("Atlas (Beta)"):Click()
		r.atlas = { HopHopQuest.Get("ui.layout") or false, T.LayoutId() or false, picked() }
		card("Standard (default)"):Click()
		r.standard = { HopHopQuest.Get("ui.layout") or false, T.LayoutId() or false, picked() }
		card("Atlas (Beta)"):Click()
		card("Atlas (Beta)"):Click("RightButton")
		r.right = { HopHopQuest.Get("ui.layout") or false, picked() }
		-- A change made elsewhere (Settings, What's new) moves the mark.
		T.SetLayout("atlas")
		r.elsewhere = picked()
		emit(r)"#,
	);
	assert_eq!(out["atlas"], json!(["atlas", "atlas", "Atlas (Beta)"]));
	assert_eq!(out["standard"], json!([false, false, "Standard (default)"]));
	assert_eq!(out["right"], json!([false, "Standard (default)"]), "right-click: the default");
	assert_eq!(out["elsewhere"], "Atlas (Beta)");
}

// Each picture is the real window drawn in that layout with the sample's On the way rows: under Standard the block is
// a panel of the window; under Atlas it is a card stacked over the window's top edge, so the picture leaves room for it.
#[test]
fn each_card_draws_the_window_in_its_layout_with_the_on_the_way_block_filled() {
	let out = run_with_atlas(
		r#"
		stub.advance(3)
		HopHopQuestWelcome.Next:Click()
		HopHopQuestWelcome.Next:Click()
		local r = { drawn = {} }
		for _, c in ipairs(WL.Cards()) do
			local copy = c.Art.psCopy
			local here = copy and copy.parts.here
			local rows = 0
			for _, row in ipairs(here and here.Rows or {}) do if row:IsShown() then rows = rows + 1 end end
			local stacked = false
			for _, ch in ipairs(copy and { copy.frame:GetChildren() } or {}) do
				local point, rel, relPoint = ch:GetPoint(1)
				if ch:IsShown() and rel == copy.frame and tostring(point):find("^BOTTOM") and tostring(relPoint):find("^TOP") then stacked = true end
			end
			r.drawn[c.Name:GetText()] = { copy ~= nil, here ~= nil and here:IsShown() or false, rows, stacked, copy and copy.frame:GetScale() < 1 or false }
		end
		-- The pictures draw the layout asked for, whatever layout is in use.
		r.inUse = T.LayoutId() or false
		emit(r)"#,
	);
	assert_eq!(out["drawn"]["Standard (default)"], json!([true, true, 2, false, true]), "Standard: the block is a panel of the window: {out}");
	assert_eq!(out["drawn"]["Atlas (Beta)"], json!([true, true, 2, true, true]), "Atlas: the block is a card over the window's top: {out}");
	assert_eq!(out["inUse"], false, "drawing the pictures changes no setting");
}

#[test]
fn the_look_page_leaves_its_own_layout_group_out_while_this_page_picks_and_has_it_back_with_the_switch_off() {
	let out = run_with_atlas(
		r#"
		stub.advance(3)
		local function groupShown()
			for _, g in ipairs(HopHopQuestWelcome.Groups) do
				if g.Title:GetText() == "Guide window layout" then return g.Title:IsShown() end
			end
			return "no group"
		end
		Wel.Show("look")
		local r = { look = key(), on = groupShown() }
		HopHopQuest.Set("fork.setupPage", false)
		r.keysOff = keys()
		r.ownsOff = WL.Owns()
		Wel.Show("look")
		r.off = groupShown()
		emit(r)"#,
	);
	assert_eq!(out["look"], "look");
	assert_eq!(out["on"], false, "one place to pick a layout in Install");
	assert!(!out["keysOff"].as_str().unwrap().contains("layout"), "the switch off takes the page away: {out}");
	assert_eq!(out["ownsOff"], false);
	assert_eq!(out["off"], true, "the look page's group is the maintainer's again");
}
