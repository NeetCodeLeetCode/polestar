//! The improved guide order on the scenario simulator (Core/GuideOrder.lua, tools/guide-order.js): for every guide the
//! overlay moves, a character of a race it covers plays the guide from its first level to its last, with the switch
//! on and off, in the guide's own order and with Fastest XP. A probe, not a test: it prints one line a guide and arm
//! for tools/guide-order.js's report.
//!
//!   GUIDE_ORDER_SIM=1 GUIDE_ORDER_ONLY=<part of a guide id> cargo test --release -p forge-addontest --test addontest \
//!     engine_guide_order_sim::probe -- --ignored --nocapture

use super::engine_scenarios::{play, Scene, FASTEST};
use serde_json::Value;

fn num(v: &Value, k: &str) -> f64 {
	v[k].as_f64().unwrap_or(0.0)
}

/// Guide id -> (faction, race, min level, max level), from the overlay's own data and the guides' headers.
fn guides(only: &str) -> Vec<(String, &'static str, String, u32, u32)> {
	let dir = forge_addontest::run::addons_dir();
	let mut out = Vec::new();
	for (faction, part) in [("Horde", "HopHopQuest_Guides_Horde"), ("Alliance", "HopHopQuest_Guides_Alliance")] {
		let data = std::fs::read_to_string(dir.join("HopHopQuest/Core/GuideOrderData.lua")).expect("GuideOrderData.lua");
		let guides = std::fs::read_to_string(dir.join(part).join("Guides.lua")).expect("Guides.lua");
		for line in data.lines().filter(|l| l.starts_with("\t[\"")) {
			let id = line.split('"').nth(1).unwrap().to_string();
			if !id.contains(only) || !id.contains(&format!("/{}/", faction.to_lowercase())) {
				continue;
			}
			// The guide's levels: the minLevel and maxLevel lines after its id in the compiled guides.
			let Some(at) = guides.find(&format!("id = \"{id}\"")) else { continue };
			let head = &guides[at..at + 700.min(guides.len() - at)];
			let level = |key: &str| head.split(key).nth(1).and_then(|r| r.trim_start_matches(" = ").split(',').next()).and_then(|v| v.trim().parse::<u32>().ok());
			let (Some(lo), Some(hi)) = (level("minLevel"), level("maxLevel")) else { continue };
			// A race the first run covers.
			let next = std::fs::read_to_string(dir.join("HopHopQuest/Core/GuideOrderData.lua")).unwrap();
			let from = next.find(&format!("[\"{id}\"]")).unwrap();
			let races = next[from..].split("races = {").nth(1).unwrap().split('}').next().unwrap().to_string();
			let race = ["Orc", "Human", "Tauren", "Troll", "Scourge", "Dwarf", "NightElf", "Gnome"].into_iter().find(|r| races.contains(&format!("\"{r}\""))).unwrap_or("Orc");
			out.push((id, faction_of(faction), race.to_string(), lo, hi));
		}
	}
	out
}

fn faction_of(f: &str) -> &'static str {
	if f == "Horde" {
		"Horde"
	} else {
		"Alliance"
	}
}

#[test]
#[ignore = "probe"]
fn probe() {
	let only = std::env::var("GUIDE_ORDER_ONLY").unwrap_or_default();
	let secs: u32 = std::env::var("GUIDE_ORDER_SECONDS").ok().and_then(|v| v.parse().ok()).unwrap_or(14400);
	for (id, faction, race, lo, hi) in guides(&only) {
		let class: &'static str = "WARRIOR";
		let race_s: &'static str = Box::leak(race.clone().into_boxed_str());
		let guide: &'static str = Box::leak(id.clone().into_boxed_str());
		for (arm, fast) in [("guide", false), ("fastest", true)] {
			let mut res = Vec::new();
			let mut failed = false;
			for on in [false, true] {
				let mut s = Scene::new(faction, race_s, class, lo, guide);
				s.seconds = secs;
				s.stop_level = hi + 1;
				if fast {
					s = s.with(FASTEST);
				}
				if !on {
					s = s.with(&[("fork.guideOrder", "false")]);
				}
				eprintln!("RUN {id} {race} {arm} on={on}");
				match std::panic::catch_unwind(|| play(&s)) {
					Ok(m) => res.push(m),
					Err(_) => {
						eprintln!("GO {id} {race} {arm}: scene failed (on={on})");
						failed = true;
						break;
					}
				}
			}
			if failed {
				continue;
			}
			let (off, on) = (&res[0], &res[1]);
			if let Some(by) = off["endedBy"].as_str() {
				eprintln!("GO {id} {race} {arm}: the run ended: {by}");
			}
			eprintln!(
				"GO {id} {race} {arm}: off {:.0}s {:.0}yd lv{:.0} | on {:.0}s {:.0}yd lv{:.0} | delta {:+.0}s {:+.0}yd stuck {}/{}",
				num(off, "seconds"),
				num(off, "yards"),
				num(off, "level"),
				num(on, "seconds"),
				num(on, "yards"),
				num(on, "level"),
				num(on, "seconds") - num(off, "seconds"),
				num(on, "yards") - num(off, "yards"),
				!off["stuck"].is_null(),
				!on["stuck"].is_null()
			);
		}
	}
}
