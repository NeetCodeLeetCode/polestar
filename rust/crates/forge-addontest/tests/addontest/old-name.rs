//! The bridge from the addon's old name (addon/HopHopQuest/Core/OldName.lua) on the whole addon: a player whose settings
//! were saved under the old saved variable names starts the new addon with the same settings, once, and a new table
//! always wins over an old one.

use forge_addontest::{emitted, Addon, RunAddon};
use serde_json::json;

const WORLD: &str = "stub.world.setLevel(12)";

fn run(saved: &str, script: &str) -> Vec<serde_json::Value> {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: WORLD.into(),
		addons: vec![Addon::name("HopHopQuest")],
		saved: vec![("HopHopQuest".into(), saved.into())],
		login: true,
		script: script.into(),
	})
}

// rename:keep-start
const OLD_DATA: &str = r#"
PolestarDB = { schema = 1, settings = { skin = "polestar", pack = "polestar-experimental" } }
PolestarLanguage = "deDE"
PolestarCharDB = { schema = 1, mark = "polestar-test" }
"#;

#[test]
fn settings_saved_under_the_old_name_start_the_new_addon_and_the_old_table_stays() {
	let out = run(
		OLD_DATA,
		r#"emit({ skin = HopHopQuest.DB().settings.skin, pack = HopHopQuest.DB().settings.pack, lang = HopHopQuestLanguage,
			mark = HopHopQuest.CharState().mark, newAccount = HopHopQuest.IsNewAccount(), newCharacter = HopHopQuest.IsNewCharacter(),
			old = PolestarDB.settings.skin, moved = HopHopQuest.OldName.Adopted() })"#,
	);
	assert_eq!(
		out[0],
		json!({ "skin": "hophopquest", "pack": "hophopquest-experimental", "lang": "deDE", "mark": "hophopquest-test", "newAccount": false,
			"newCharacter": false, "old": "polestar", "moved": ["HopHopQuestDB", "HopHopQuestLanguage", "HopHopQuestCharDB"] })
	);
}

#[test]
fn a_new_table_wins_over_the_old_one_even_when_it_is_empty() {
	let out = run(
		&format!("{OLD_DATA}\nHopHopQuestDB = {{ schema = 1, settings = {{}} }}\nHopHopQuestCharDB = {{ schema = 1 }}"),
		"emit({ skin = HopHopQuest.DB().settings.skin, mark = HopHopQuest.CharState().mark, moved = HopHopQuest.OldName.Adopted() })",
	);
	assert_eq!(out[0], json!({ "moved": ["HopHopQuestLanguage"] }));
}

#[test]
fn with_nothing_to_move_the_account_and_the_character_start_fresh_so_setup_opens() {
	let out = run("", "emit({ newAccount = HopHopQuest.IsNewAccount(), newCharacter = HopHopQuest.IsNewCharacter(), moved = #HopHopQuest.OldName.Adopted() })");
	assert_eq!(out[0], json!({ "newAccount": true, "newCharacter": true, "moved": 0 }));
}

#[test]
fn old_settings_that_cannot_be_read_do_not_stop_the_addon_and_the_account_starts_fresh() {
	let out = run(
		"local real = pairs\nPolestarDB = { settings = { a = 1 } }\nPolestarCharDB = { schema = 1 }\npairs = function(t) if t == PolestarDB then error(\"corrupt\") end return real(t) end",
		"emit({ newAccount = HopHopQuest.IsNewAccount(), newCharacter = HopHopQuest.IsNewCharacter(), moved = HopHopQuest.OldName.Adopted(), a = HopHopQuest.DB().settings.a })",
	);
	assert_eq!(out[0], json!({ "newAccount": true, "newCharacter": false, "moved": ["HopHopQuestCharDB"] }));
}

#[test]
fn the_old_global_name_reaches_the_addon_for_add_ons_written_against_it() {
	let out = run("", "emit({ same = _G[\"Pole\" .. \"star\"] == HopHopQuest })");
	assert_eq!(out[0], json!({ "same": true }));
}
// rename:keep-end
