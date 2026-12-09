//! What answers to the addon's old name (addon/HopHopQuest/Core/OldName.lua) on the whole addon: nothing saved under the
//! old name moves, so a player starts as on a fresh install and setup opens.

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
fn settings_saved_under_the_old_name_are_left_alone_and_the_account_starts_fresh() {
	let out = run(
		OLD_DATA,
		r#"emit({ lang = HopHopQuestLanguage, mark = HopHopQuest.CharState().mark,
			newAccount = HopHopQuest.IsNewAccount(), newCharacter = HopHopQuest.IsNewCharacter(), old = PolestarDB.settings.skin })"#,
	);
	assert_eq!(out[0], json!({ "newAccount": true, "newCharacter": true, "old": "polestar" }));
}

#[test]
fn a_fresh_install_opens_setup_for_the_account_and_the_character() {
	let out = run("", "emit({ newAccount = HopHopQuest.IsNewAccount(), newCharacter = HopHopQuest.IsNewCharacter() })");
	assert_eq!(out[0], json!({ "newAccount": true, "newCharacter": true }));
}

#[test]
fn the_old_global_name_reaches_the_addon_for_add_ons_written_against_it() {
	let out = run("", "emit({ same = _G[\"Pole\" .. \"star\"] == HopHopQuest })");
	assert_eq!(out[0], json!({ "same": true }));
}
// rename:keep-end
