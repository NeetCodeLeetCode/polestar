//! A simulated player that follows only the arrow, with a clock, XP and events.

use crate::playtest::SIMULATE;

/// Lua defining `ARROW.run(options)` (tests/lua/arrow_player.lua): it plays the open guide on stub_world.lua by
/// walking to the place the arrow leads to and doing the goal there, and returns the time, XP, yards, reversals,
/// stuck state and CPU and memory it measured. It does each goal the way the simulated player of the guide tests
/// does ([`SIMULATE`]'s act, loaded here without its loop), apart from the quest work, which carries the clock and
/// the XP. Run it in `script` after the guide is set. Read from the checkout the tests run in
/// ([`crate::run::root`]), not baked in when they are built.
/// Flights, boats and the Hearthstone come from tests/lua/sim_travel.lua, which reads the shipped travel data
/// (addon/HopHopQuest/Nav/TravelData.lua) as data. The price of kills at a camp of a given size comes from
/// addon/HopHopQuest/Core/Course/CampModel.lua (`CAMP_MODEL`), the model the addon and the camp sim (tools/camp-sim) read too.
pub static ARROW_PLAYER: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
	format!(
		"SIM_ACT_ONLY = true\n(function()\n{}\nend)()\nSIM_ACT_ONLY = nil\n{}\nCAMP_MODEL = (function(...)\n{}\nend)()\n{}",
		SIMULATE.as_str(),
		SIM_TRAVEL.as_str(),
		read("addon/HopHopQuest/Core/Course/CampModel.lua"),
		read("tests/lua/arrow_player.lua")
	)
});

/// Lua defining `SIM_TRAVEL` (tests/lua/sim_travel.lua: flights, boats, inns) and `TRAVEL_DATA_FILE`, the shipped
/// travel data it loads. Part of [`ARROW_PLAYER`]; alone, it needs no open guide (a returning character's state is
/// set with it before the login).
pub static SIM_TRAVEL: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
	let data = crate::run::addons_dir().join("HopHopQuest/Nav/TravelData.lua");
	format!("{}\nTRAVEL_DATA_FILE = {:?}", read("tests/lua/sim_travel.lua"), data.display().to_string())
});

fn read(rel: &str) -> String {
	let file = crate::run::root().join(rel);
	std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
}
