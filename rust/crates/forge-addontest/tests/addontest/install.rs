//! A mixed install (Core/Data.lua, Data.CheckInstall): HopHopQuest folders from different versions, the usual
//! cause when something works for one player and not another until they reinstall. At login every HopHopQuest_*
//! folder in the AddOns list, loaded or not, is compared with HopHopQuest's own version and one chat line names
//! the odd ones; the report (UI/Report.lua) carries the same fact. HopHopQuest_Recorder ships in a zip of its own
//! and community addons are never named HopHopQuest_*, so neither counts; a folder without a version is unknown,
//! not a mismatch; the folders 0.4.3 folded into others have a line of their own (codex.rs). The stub's default
//! TOC version is "0.1.0-test" for every addon, HopHopQuest included.

use forge_addontest::{emitted, is_match, Addon, RunAddon};
use serde_json::Value;

const CORE: &[&str] = &["Core/Init.lua", "Core/Compat.lua", "Core/Data.lua", "Core/LuaChunks.lua", "Core/Names.lua", "Core/GuideTexts.lua", "Core/Guides.lua"];
const UI: &[&str] = &["Core/Core.xml", "Theme/Theme.xml", "UI/UI.xml"];

// A release's folders, each "name" or "name=version" (version "" for a TOC without one), as the AddOns list.
fn addons_lua(addons: &[&str]) -> String {
	let mut list = Vec::new();
	let mut meta = Vec::new();
	for a in addons {
		let (name, version) = a.split_once('=').map_or((*a, None), |(n, v)| (n, Some(v)));
		list.push(format!("{{ name = \"{name}\" }}"));
		if let Some(v) = version {
			meta.push(format!("stub.addonMeta[\"{name}\"] = {{ Version = \"{v}\" }}"));
		}
	}
	format!("stub.addons = {{ {} }}\n{}", list.join(", "), meta.join("\n"))
}

const RELEASE: &[&str] = &[
	"HopHopQuest",
	"HopHopQuest_Guides",
	"HopHopQuest_Guides_Alliance",
	"HopHopQuest_Guides_Horde",
	"HopHopQuest_Codex",
	"HopHopQuest_QuestDB",
	"HopHopQuest_ItemDB",
	"HopHopQuest_Nav",
	"HopHopQuest_Nav_EK",
	"HopHopQuest_Nav_Kalimdor",
	"HopHopQuest_FreeMode",
	"HopHopQuest_Options",
	"HopHopQuest_Skins",
	"HopHopQuest_Arcade",
	"HopHopQuest_deDE",
	"HopHopQuest_zhCN",
];

fn with(changes: &[&str]) -> Vec<String> {
	let mut out: Vec<String> = RELEASE.iter().map(|s| s.to_string()).collect();
	for c in changes {
		let name = c.split('=').next().unwrap();
		match out.iter_mut().find(|a| a.split('=').next() == Some(name)) {
			Some(a) => *a = c.to_string(),
			None => out.push(c.to_string()),
		}
	}
	out
}

fn login(addons: &[String]) -> Value {
	let refs: Vec<&str> = addons.iter().map(String::as_str).collect();
	emitted(&RunAddon {
		before: addons_lua(&refs),
		addons: vec![Addon::files("HopHopQuest", CORE)],
		login: true,
		script: r#"
local missing, stale = HopHopQuest.Data.CheckInstall()
local said = {}
for _, m in ipairs(stub.messages) do if m:find("delete every HopHopQuest folder", 1, true) then said[#said + 1] = m end end
emit({ missing = table.concat(missing, ","), stale = table.concat(stale, ","), said = said })"#
			.into(),
		..Default::default()
	})
	.remove(0)
}

fn said(out: &Value) -> Vec<String> {
	out["said"].as_array().map(|a| a.iter().map(|s| s.as_str().unwrap().to_string()).collect()).unwrap_or_default()
}

#[test]
fn a_mixed_install_names_every_folder_from_another_version_once_loaded_or_not_with_how_to_reinstall() {
	// Folders HopHopQuest loads only for another faction, another language or on demand, left from an older zip.
	let out = login(&with(&["HopHopQuest_Guides_Horde=0.3.4", "HopHopQuest_Nav_EK=0.3.4", "HopHopQuest_zhCN=0.3.3", "HopHopQuest_Arcade=0.3.4"]));
	let stale: Vec<&str> = out["stale"].as_str().unwrap().split(',').collect();
	for s in ["HopHopQuest_Guides_Horde 0.3.4", "HopHopQuest_Nav_EK 0.3.4", "HopHopQuest_zhCN 0.3.3", "HopHopQuest_Arcade 0.3.4"] {
		assert!(stale.contains(&s), "{s} in {stale:?}");
	}
	assert_eq!(stale.len(), 4, "{stale:?}");
	let said = said(&out);
	assert_eq!(said.len(), 1, "one line: {said:?}");
	assert!(is_match(&said[0], r"HopHopQuest\|r: Your install is mixed or incomplete \(HopHopQuest 0\.1\.0-test, "), "{}", said[0]);
	assert!(is_match(&said[0], r"HopHopQuest_Guides_Horde 0\.3\.4") && is_match(&said[0], r"HopHopQuest_Nav_EK 0\.3\.4") && is_match(&said[0], r"HopHopQuest_zhCN 0\.3\.3"), "{}", said[0]);
	assert!(is_match(&said[0], r"HopHopQuest_Arcade 0\.3\.4"), "{}", said[0]);
	assert!(is_match(&said[0], r#"delete every HopHopQuest folder in Interface/AddOns.*Polestar Client.*CurseForge app.*not "Source code""#), "{}", said[0]);
}

#[test]
fn an_install_of_one_version_says_nothing_whatever_version_the_recorder_or_a_community_addon_has() {
	let out = login(&with(&["HopHopQuest_Recorder=0.3.1", "HopHopQuestPack_JoesRoutes=1.2.0", "HopHopQuestPack_JoesRoutes_Horde=1.2.0"]));
	assert_eq!(out["stale"], "");
	assert_eq!(out["missing"], "");
	assert!(said(&out).is_empty(), "{:?}", said(&out));
}

#[test]
fn a_folder_without_a_version_is_unknown_not_a_mismatch_and_so_is_hophopquest_without_one() {
	let out = login(&with(&["HopHopQuest_Nav_Kalimdor=", "HopHopQuest_ItemDB="]));
	assert_eq!(out["stale"], "");
	assert!(said(&out).is_empty(), "{:?}", said(&out));
	// HopHopQuest's own TOC without a version: nothing to compare the others with.
	let out = login(&with(&["HopHopQuest="]));
	assert_eq!(out["stale"], "");
	assert!(said(&out).is_empty(), "{:?}", said(&out));
}

// 0.4.2 shipped the walking maps' regions as 127 folders of their own (HopHopQuest_Nav_R<map>_<row>_<col>); since
// 0.4.2.1 they are inside HopHopQuest_Nav_EK and HopHopQuest_Nav_Kalimdor (#3396). An update that leaves them behind gets
// one line saying to delete them, never 127 names in the mixed-install line.
#[test]
fn the_region_folders_left_from_0_4_2_get_one_line_saying_to_delete_them_and_are_not_a_mixed_install() {
	let addons = with(&["HopHopQuest_Nav_R0_6_6=0.4.2", "HopHopQuest_Nav_R1_5_9=0.4.2", "HopHopQuest_Nav_R2991_7_7=0.4.2"]);
	let refs: Vec<&str> = addons.iter().map(String::as_str).collect();
	let out = emitted(&RunAddon {
		before: addons_lua(&refs),
		addons: vec![Addon::files("HopHopQuest", CORE)],
		login: true,
		script: r#"
local missing, stale, _, regions = HopHopQuest.Data.CheckInstall()
local said = {}
for _, m in ipairs(stub.messages) do if m:find("HopHopQuest_Nav_R", 1, true) or m:find("mixed", 1, true) then said[#said + 1] = m end end
emit({ missing = table.concat(missing, ","), stale = table.concat(stale, ","), regions = regions, said = said })"#
			.into(),
		..Default::default()
	})
	.remove(0);
	assert_eq!((out["missing"].as_str(), out["stale"].as_str(), out["regions"].as_f64()), (Some(""), Some(""), Some(3.0)));
	let said = said(&out);
	assert_eq!(said.len(), 1, "one line: {said:?}");
	assert!(
		is_match(
			&said[0],
			r"no longer uses its 3 walking map folders named HopHopQuest_Nav_R .*HopHopQuest_Nav_EK and HopHopQuest_Nav_Kalimdor.*delete the HopHopQuest_Nav_R folders from Interface/AddOns"
		),
		"{}",
		said[0]
	);
}

// The settings window (HopHopQuest_Options) loads on demand but ships in every release: a copy without the folder is
// named at login (the settings could not open).
#[test]
fn a_copy_without_the_settings_folder_is_named_at_login() {
	let without: Vec<String> = RELEASE.iter().filter(|n| **n != "HopHopQuest_Options").map(|s| s.to_string()).collect();
	let out = login(&without);
	assert_eq!(out["missing"], "HopHopQuest_Options");
	assert_eq!(out["stale"], "");
	let said = said(&out);
	assert_eq!(said.len(), 1, "one line: {said:?}");
	assert!(is_match(&said[0], r"HopHopQuest_Options not installed"), "{}", said[0]);
}

#[test]
fn a_copy_without_the_handin_planner_folder_is_named_at_login() {
	let without: Vec<String> = RELEASE.iter().filter(|n| **n != "HopHopQuest_FreeMode").map(|s| s.to_string()).collect();
	let out = login(&without);
	assert_eq!(out["missing"], "HopHopQuest_FreeMode");
	assert_eq!(out["stale"], "");
	let said = said(&out);
	assert_eq!(said.len(), 1, "one line: {said:?}");
	assert!(is_match(&said[0], r"HopHopQuest_FreeMode not installed"), "{}", said[0]);
}

#[test]
fn the_report_and_the_bug_report_text_carry_the_mixed_install() {
	let run = |addons: Vec<String>| {
		let refs: Vec<&str> = addons.iter().map(String::as_str).collect();
		emitted(&RunAddon {
			stubs: vec!["stub_ui.lua"],
			before: addons_lua(&refs),
			addons: vec![Addon::files("HopHopQuest", UI)],
			script: r#"uistub.install()
stub.login()
local R = HopHopQuest.UI.Report
local d = R.Details()
local line
for _, l in ipairs(d.lines) do if l:find("^Install:") then line = l end end
emit({ line = line or "", text = R.Text("The quest log did not sync.", d), issue = R.IssueURL("The quest log did not sync.", d) })"#
				.into(),
			..Default::default()
		})
		.remove(0)
	};
	let out = run(with(&["HopHopQuest_Guides_Horde=0.3.4", "HopHopQuest_Nav_EK=0.3.4"]));
	let line = out["line"].as_str().unwrap();
	assert!(is_match(line, r"^Install: mixed: HopHopQuest 0\.1\.0-test, HopHopQuest_Guides_Horde 0\.3\.4, HopHopQuest_Nav_EK 0\.3\.4$"), "{line}");
	assert!(out["text"].as_str().unwrap().contains(line), "the report to paste has it");
	assert!(out["issue"].as_str().unwrap().contains("Install%3A%20mixed"), "the GitHub issue has it");
	let out = run(with(&[]));
	assert_eq!(out["line"], "", "a sound install adds no line");
}
