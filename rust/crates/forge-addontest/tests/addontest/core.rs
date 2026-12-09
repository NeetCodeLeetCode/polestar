//! Core plumbing (addon/HopHopQuest/Core/Init.lua): message bus, settings, lifecycle, slash commands.

use forge_addontest::{emitted, fake_locale, Addon, RunAddon};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::Path;

fn core() -> Addon {
	Addon::files("HopHopQuest", &["Core/Init.lua"])
}

#[test]
fn a_handler_removed_during_dispatch_does_not_make_the_bus_skip_the_next_one() {
	let out = emitted(&RunAddon {
		addons: vec![core()],
		script: r#"
			local calls = {}
			local a
			a = HopHopQuest.On("X", function() calls[#calls + 1] = "a"; HopHopQuest.Off(a) end)
			HopHopQuest.On("X", function() calls[#calls + 1] = "b" end)
			HopHopQuest.Fire("X")
			HopHopQuest.Fire("X")
			emit(calls)"#
			.into(),
		..Default::default()
	});
	assert_eq!(out[0], json!(["a", "b", "b"]));
}

#[test]
fn one_failing_handler_does_not_stop_the_others() {
	let out = emitted(&RunAddon {
		addons: vec![core()],
		script: r#"
			local errors, calls = {}, {}
			geterrorhandler = function() return function(e) errors[#errors + 1] = tostring(e) end end
			HopHopQuest.On("X", function() error("boom") end)
			HopHopQuest.On("X", function(v) calls[#calls + 1] = v end)
			HopHopQuest.Fire("X", 7)
			emit({ errors = #errors, calls = calls })"#
			.into(),
		..Default::default()
	});
	assert_eq!(out[0], json!({ "errors": 1, "calls": [7] }));
}

#[test]
fn settings_fall_back_to_defaults_store_only_non_default_values_and_announce_changes() {
	let out = emitted(&RunAddon {
		addons: vec![core()],
		script: r#"
			HopHopQuest.RegisterDefaults("ui", { scale = 1, locked = false })
			local seen = {}
			HopHopQuest.On("SETTING_CHANGED", function(p, v) seen[#seen + 1] = p .. "=" .. tostring(v) end)
			local before = HopHopQuest.Get("ui.scale")
			HopHopQuest.Set("ui.scale", 1.25)
			local stored = HopHopQuestDB.settings.ui.scale
			HopHopQuest.Set("ui.scale", 1)
			emit({ before = before, stored = stored, cleared = HopHopQuestDB.settings.ui.scale == nil, now = HopHopQuest.Get("ui.scale"), seen = seen })"#
			.into(),
		..Default::default()
	});
	assert_eq!(out[0], json!({ "before": 1, "stored": 1.25, "cleared": true, "now": 1, "seen": ["ui.scale=1.25", "ui.scale=1"] }));
}

#[test]
fn settings_survive_savedvariables_coming_back_nil_after_a_cold_restart() {
	let out = emitted(&RunAddon {
		addons: vec![core()],
		script: r#"
			HopHopQuest.RegisterDefaults("nav", { arrow = true })
			HopHopQuest.Set("nav.arrow", false)
			HopHopQuestDB = nil      -- the client failed to restore the file
			HopHopQuestCharDB = nil
			local state = HopHopQuest.CharState()
			emit({ arrow = HopHopQuest.Get("nav.arrow"), manual = type(state.manual), flags = type(state.flags) })"#
			.into(),
		..Default::default()
	});
	assert_eq!(out[0], json!({ "arrow": true, "manual": "table", "flags": "table" }));
}

#[test]
fn restored_savedvariables_are_used_once_addon_loaded_fires() {
	let out = emitted(&RunAddon {
		addons: vec![core()],
		saved: vec![("HopHopQuest".into(), "HopHopQuestDB = { schema = 1, settings = { ui = { scale = 0.9 } } }".into())],
		script: r#"
			HopHopQuest.RegisterDefaults("ui", { scale = 1 })
			emit(HopHopQuest.Get("ui.scale"))"#
			.into(),
		..Default::default()
	});
	assert_eq!(out[0], 0.9);
}

#[test]
fn init_and_login_callbacks_run_in_order_and_late_registrations_run_at_once() {
	let out = emitted(&RunAddon {
		before: "__order = {}".into(),
		addons: vec![Addon::files("HopHopQuest", &["Core/Init.lua"])],
		login: true,
		script: r#"
			HopHopQuest.OnLogin(function() __order[#__order + 1] = "late-login" end)
			emit(__order)"#
			.into(),
		..Default::default()
	});
	assert_eq!(out[0], json!(["late-login"]));

	let ordered = emitted(&RunAddon {
		before: r#"
			__order = {}
			local realLoad = loadfile
			loadfile = function(path)
				local chunk, err = realLoad(path)
				if not chunk then return nil, err end
				return function(...)
					chunk(...)
					local ns = HopHopQuest
					ns.OnInit(function() __order[#__order + 1] = "init1" end)
					ns.OnLogin(function() __order[#__order + 1] = "login1" end)
					ns.OnInit(function() __order[#__order + 1] = "init2" end)
					ns.OnLogin(function() __order[#__order + 1] = "login2" end)
				end
			end"#
			.into(),
		addons: vec![core()],
		script: r#"
			__order[#__order + 1] = "loaded"
			stub.login()
			emit(__order)"#
			.into(),
		..Default::default()
	});
	assert_eq!(ordered[0], json!(["init1", "init2", "loaded", "login1", "login2"]));
}

#[test]
fn slash_command_bare_toggles_the_frame_names_dispatch_with_the_rest_of_the_line_unknown_prints_help() {
	let out = emitted(&RunAddon {
		addons: vec![core()],
		script: r#"
			local got = {}
			HopHopQuest.On("TOGGLE_FRAME", function() got[#got + 1] = "toggle" end)
			HopHopQuest.RegisterCommand("Goto", function(rest) got[#got + 1] = "goto:" .. rest end, "help text")
			SlashCmdList.HOPHOPQUEST("")
			SlashCmdList.HOPHOPQUEST("  goto   12 extra  ")
			local before = #stub.messages
			SlashCmdList.HOPHOPQUEST("nope")
			local printed = table.concat(stub.messages, "\n", before + 1)
			emit({ got = got, mentionsUnknown = printed:find("nope", 1, true) ~= nil, listsGoto = printed:find("/hophopquest goto", 1, true) ~= nil })"#
			.into(),
		..Default::default()
	});
	assert_eq!(out[0], json!({ "got": ["toggle", "goto:12 extra"], "mentionsUnknown": true, "listsGoto": true }));
}

#[test]
fn hophopquest_help_prints_each_line_in_the_client_language_core_s_own_commands_too() {
	let out = emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		before: fake_locale(
			"itIT",
			&[
				("Commands", "Befehle"),
				("Show the guide window", "Guide-Fenster anzeigen"),
				("Open settings", "Einstellungen öffnen"),
				("Toggle debug output", "Debug-Ausgabe umschalten"),
				("Look at the step before", "Vorherigen Schritt ansehen"),
			],
		),
		addons: vec![Addon::files("HopHopQuest", &["Core/Core.xml"])],
		script: r#"
			SlashCmdList.HOPHOPQUEST("help")
			local lines = {}
			for _, m in ipairs(stub.messages) do
				local name, help = m:match("/hophopquest (%S+)  |cff8a8f98(.*)|r$")
				if name then lines[name] = help end
			end
			emit({ title = stub.messages[1]:find("Befehle", 1, true) ~= nil, show = lines.show, options = lines.options, debug = lines.debug, prev = lines.prev, hide = lines.hide })"#
			.into(),
		..Default::default()
	});
	assert_eq!(
		out[0],
		json!({
			"title": true,
			"show": "Guide-Fenster anzeigen",
			"options": "Einstellungen öffnen",
			"debug": "Debug-Ausgabe umschalten",
			"prev": "Vorherigen Schritt ansehen",
			"hide": "Hide or show everything HopHopQuest shows (hide arrow: keep the arrow when hidden)",
		})
	);
}

#[test]
fn lc_a_word_with_two_meanings_has_a_key_per_meaning_english_while_untranslated() {
	let run = |strings: &[(&str, &str)]| -> Value {
		emitted(&RunAddon {
			before: fake_locale("itIT", strings),
			addons: vec![core()],
			// Only Init.lua: Core/Locale.lua's ask for the language folder, by hand.
			script: r#"C_AddOns.LoadAddOn("HopHopQuest_itIT")
emit({ button = HopHopQuest.L["Back"], chest = HopHopQuest.LC("boss", "Chest") })"#
				.into(),
			..Default::default()
		})
		.remove(0)
	};
	assert_eq!(run(&[("Back", "Indietro"), ("boss: Chest", "Forziere")]), json!({ "button": "Indietro", "chest": "Forziere" }));
	assert_eq!(run(&[("Back", "Indietro")]), json!({ "button": "Indietro", "chest": "Chest" }));
}

#[test]
fn registering_an_event_the_client_does_not_know_returns_false_instead_of_erroring() {
	let out = emitted(&RunAddon {
		addons: vec![core()],
		script: r#"
			local real = stub.Methods.RegisterEvent
			stub.Methods.RegisterEvent = function(self, ev)
				if ev == "NOT_A_FOREVER_EVENT" then error("Attempt to register unknown event") end
				return real(self, ev)
			end
			local ok1 = HopHopQuest.RegisterEvent("NOT_A_FOREVER_EVENT", function() end)
			local hits = 0
			local ok2 = HopHopQuest.RegisterEvent("QUEST_ACCEPTED", function(_, id) hits = hits + id end)
			stub.fire("QUEST_ACCEPTED", 5)
			emit({ ok1 = ok1, ok2 = ok2, hits = hits })"#
			.into(),
		..Default::default()
	});
	assert_eq!(out[0], json!({ "ok1": false, "ok2": true, "hits": 5 }));
}

#[test]
fn every_slash_command_is_registered_by_exactly_one_module_a_second_registration_would_silently_replace_the_first() {
	let root = forge_addontest::run::addons_dir();
	let re = regex::Regex::new(r#"RegisterCommand\("([^"]+)""#).unwrap();
	let mut seen: BTreeMap<String, Vec<String>> = BTreeMap::new();
	fn walk(dir: &Path, root: &Path, re: &regex::Regex, seen: &mut BTreeMap<String, Vec<String>>) {
		for e in std::fs::read_dir(dir).unwrap() {
			let e = e.unwrap();
			let p = e.path();
			if e.file_type().unwrap().is_dir() {
				walk(&p, root, re, seen);
			} else if e.file_name().to_string_lossy().ends_with(".lua") {
				// The walking maps' parts may hold zlib bytes in their literals (maps format 5): not UTF-8.
				let text = String::from_utf8_lossy(&std::fs::read(&p).unwrap()).into_owned();
				for m in re.captures_iter(&text) {
					let name = m[1].to_lowercase();
					seen.entry(name).or_default().push(p.strip_prefix(root).unwrap().display().to_string());
				}
			}
		}
	}
	walk(&root, &root, &re, &mut seen);
	let dupes: Vec<String> = seen.iter().filter(|(_, files)| files.len() > 1).map(|(name, files)| format!("{name}: {}", files.join(", "))).collect();
	assert_eq!(dupes, Vec::<String>::new());
}

#[test]
fn formatdistance_yards_or_metres_rounding_kilometres_from_1000_m_and_the_rares_form() {
	let out = emitted(&RunAddon {
		addons: vec![core()],
		script: r#"
			local F = HopHopQuest.FormatDistance
			HopHopQuest.RegisterDefaults("nav", { distanceUnit = "yards" })
			local rares = { round = 5, compact = true }
			local yd = { F(120.4), F(0.6), F(1500), F(83, rares), F(998, rares), F(1500, rares) }
			HopHopQuest.Set("nav.distanceUnit", "metres")
			local m = { F(120.4), F(0.6), F(1093), F(1094), F(1500), F(83, rares), F(1092, rares), F(1500, rares) }
			emit({ yd = yd, m = m })"#
			.into(),
		..Default::default()
	});
	assert_eq!(out[0]["yd"], json!(["120 yd", "1 yd", "1500 yd", "85 yd", "1000 yd", "1.5k yd"]));
	// 0.9144 m to the yard: 1093 yd = 999.4 m, 1094 yd = 1000.4 m; with rares' rounding 1092 yd = 998.5 m reads 1000 m, so 1.0 km.
	assert_eq!(out[0]["m"], json!(["110 m", "1 m", "999 m", "1.0 km", "1.4 km", "75 m", "1.0 km", "1.4 km"]));
}

#[test]
fn a_timer_or_onupdate_error_is_caught_noted_and_passed_on_once_per_half_minute_and_the_rolling_log_keeps_the_last_200_lines() {
	let out = emitted(&RunAddon {
		addons: vec![core()],
		script: r#"
			local raised = 0
			geterrorhandler = function() return function() raised = raised + 1 end end
			local ran = 0
			HopHopQuest.After(0, function() error("tick broke", 0) end)
			HopHopQuest.After(0, function() ran = ran + 1 end)
			stub.runTimers()
			local f = CreateFrame("Frame")
			f:SetScript("OnUpdate", HopHopQuest.Safe(function() error("tick broke", 0) end))
			stub.RunScript(f, "OnUpdate", 0.1)
			local first = { raised = raised, ran = ran, noted = HopHopQuest.Errors()[1].count }
			stub.advance(31)
			stub.RunScript(f, "OnUpdate", 0.1)
			local later = raised
			for i = 1, 205 do HopHopQuest.Debug("line", i) end
			local log = HopHopQuest.DebugLog()
			emit({ first = first, later = later, logged = #log, oldest = log[1]:match("line %d+$"), newest = log[#log]:match("line %d+$"),
				tail = #HopHopQuest.DebugLog(3), safeNil = HopHopQuest.Safe(nil) == nil })"#
			.into(),
		..Default::default()
	});
	assert_eq!(out[0]["first"], json!({ "raised": 1, "ran": 1, "noted": 2 }), "the same message raised once, noted twice; the next timer still ran");
	assert_eq!(out[0]["later"], 2, "half a minute on, it is passed on again");
	assert_eq!(out[0]["logged"], 200);
	assert_eq!(out[0]["oldest"], "line 6");
	assert_eq!(out[0]["newest"], "line 205");
	assert_eq!(out[0]["tail"], 3);
	assert_eq!(out[0]["safeNil"], true);
}
