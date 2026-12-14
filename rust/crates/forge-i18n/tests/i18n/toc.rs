//! The game's AddOns list in every client language (tests/i18n-toc.test.js): each HopHopQuest addon's TOC
//! carries `## Title-<locale>` and `## Notes-<locale>` for every locale, as forge-guide's toc.rs
//! writes them, the committed TOCs and the generated ones alike.

use crate::root;
use forge_guide::locales::{CLIENT_LOCALE_CODES, LOCALE_CODES};
use forge_guide::toc::{language_addon, language_toc, retired_language_addons, toc_lines, toc_text};
use std::collections::HashMap;

fn fields(text: &str) -> HashMap<String, String> {
	let re = regex::Regex::new(r"(?m)^## ([\w-]+):[ \t]*(.*?)[ \t]*$").unwrap();
	re.captures_iter(text).map(|m| (m[1].to_string(), m[2].to_string())).collect()
}

fn tocs() -> Vec<String> {
	let dir = root().join("addon");
	let mut out: Vec<String> = std::fs::read_dir(&dir)
		.unwrap()
		.flatten()
		.map(|e| e.file_name().to_string_lossy().into_owned())
		// HopHopQuest_Arcade lives in its own repository (submodule here for tests) and owns its own TOC.
		.filter(|d| d != "HopHopQuest_Arcade" && dir.join(d).join(format!("{d}.toc")).exists())
		.collect();
	out.sort();
	out
}

#[test]
fn every_addon_toc_names_the_addon_in_every_client_language_as_toc_rs_has_it() {
	let tocs = tocs();
	assert!(tocs.iter().any(|t| t == "HopHopQuest") && tocs.iter().any(|t| t == "HopHopQuest_Guides") && tocs.iter().any(|t| t == "HopHopQuest_ruRU"));
	for addon in &tocs {
		let f = fields(&std::fs::read_to_string(root().join("addon").join(addon).join(format!("{addon}.toc"))).unwrap());
		for (l, title, notes) in toc_text(addon).unwrap() {
			assert_eq!(f.get(&format!("Title-{l}")), Some(&title), "{addon} Title-{l}");
			assert_eq!(f.get(&format!("Notes-{l}")), Some(&notes), "{addon} Notes-{l}");
		}
	}
}

#[test]
fn the_translations_keep_hophopquests_name_fill_every_locale_and_the_language_folders_name_their_language() {
	let fill = regex::Regex::new(r"%[0-9]").unwrap();
	for addon in [
		"HopHopQuest",
		"HopHopQuest_Codex",
		"HopHopQuest_Guides",
		"HopHopQuest_ItemDB",
		"HopHopQuest_Nav",
		"HopHopQuest_Options",
		"HopHopQuest_QuestDB",
		"HopHopQuest_Recorder",
		"HopHopQuest_deDE",
		"HopHopQuest_zhTW",
	] {
		let t = toc_text(addon).unwrap();
		assert_eq!(t.len(), CLIENT_LOCALE_CODES.len());
		for (l, title, notes) in t {
			assert!((title.contains("HopHopQuest") || (addon == "HopHopQuest" && title == "HopHopQuest")) && !notes.is_empty(), "{addon} {l}");
			assert!(!fill.is_match(&format!("{title}{notes}")), "{addon} {l} filled");
		}
	}
	assert!(toc_text("HopHopQuest_deDE").unwrap().iter().any(|(l, _, n)| *l == "ruRU" && n.contains("немецкий")));
	assert!(toc_text("HopHopQuest_deDE").unwrap().iter().any(|(l, t, _)| *l == "deDE" && t == "HopHopQuest - Deutsch"));
	assert_eq!(toc_lines("HopHopQuest_Codex").len(), CLIENT_LOCALE_CODES.len() * 2);
	assert!(toc_text("HopHopQuest_Unknown").is_err());
	assert!(toc_text("HopHopQuest_Names_deDE").is_err(), "the old folders have none");
}

#[test]
fn every_hophopquest_folder_sits_in_hophopquests_group_one_language_folder_per_language_none_of_the_old_ones_510() {
	let tocs = tocs();
	let missing: Vec<String> = LOCALE_CODES.iter().map(|l| language_addon(l)).filter(|d| !tocs.contains(d)).collect();
	assert!(missing.is_empty(), "the language folders: {missing:?} missing");
	// The two faction parts (HopHopQuest_Guides_Alliance, _Horde; format 8) stay folders of their own: each loads on demand.
	for part in ["HopHopQuest_Guides_Alliance", "HopHopQuest_Guides_Horde"] {
		assert!(tocs.iter().any(|t| t == part), "{part}");
	}
	let old: Vec<&String> = tocs.iter().filter(|d| LOCALE_CODES.iter().any(|l| retired_language_addons(l).contains(d))).collect();
	assert!(old.is_empty(), "HopHopQuest_Guides_<locale> and HopHopQuest_Names_<locale> are gone: {old:?}");
	// The folders built locally (gitignored) may come from an older forge: their builders' tests check them.
	let local = ["HopHopQuest_QuestDB", "HopHopQuest_Codex", "HopHopQuest_Travel"];
	// One collapsible "HopHopQuest" heading (only a category folds in the client's AddOns list), HopHopQuest's
	// own folders indented under it (a group only indents).
	for addon in tocs.iter().filter(|d| !local.contains(&d.as_str())) {
		let f = fields(&std::fs::read_to_string(root().join("addon").join(addon).join(format!("{addon}.toc"))).unwrap());
		assert_eq!(f.get("Category").map(String::as_str), Some("HopHopQuest"), "{addon} is missing ## Category: HopHopQuest");
		if addon != "HopHopQuest" {
			assert_eq!(f.get("Group").map(String::as_str), Some("HopHopQuest"), "{addon} is missing ## Group: HopHopQuest");
		}
	}
	// The writers of a language folder write the one TOC alike, and it lists the interface strings too.
	for l in LOCALE_CODES {
		let name = language_addon(l);
		let dir = root().join("addon").join(&name);
		let text = std::fs::read_to_string(dir.join(format!("{name}.toc"))).unwrap();
		let f = fields(&text);
		assert_eq!(text, language_toc(l, &f["Interface"], &f["Version"]), "{name}");
		// A language with no game client (trTR) has no names or subzones of its own.
		let client = CLIENT_LOCALE_CODES.contains(&l);
		for file in ["Interface.lua", "Names.lua", "Subzones.lua", "Texts.lua"].into_iter().filter(|f| client || !matches!(*f, "Names.lua" | "Subzones.lua")) {
			assert!(dir.join(file).exists(), "{name}/{file}");
		}
	}
}
