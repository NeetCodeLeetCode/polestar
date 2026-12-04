//! The guide order sweep on the scenario simulator (tools/guide-order-sweep.js): a list of jobs, each one guide played
//! from its first level to its last by one race, with the guide's overlay off and on. The overlay data is whatever
//! Core/GuideOrderData.lua holds in the tree the probe runs from, so one tree holds one candidate a guide.
//! A probe, not a test: one JSON line a job on stderr (and in SWEEP_OUT).
//!
//!   SWEEP_JOBS=jobs.json SWEEP_OUT=out.jsonl cargo test --release -p forge-addontest --test addontest \
//!     engine_guide_order_sweep::probe -- --ignored --nocapture
//!
//! A job is { tag, id, faction, race, class, lo, hi, fastest, seed, arms, oneGuide }. SWEEP_PART=<k>/<n> plays every n-th job from k.

use super::engine_scenarios::{play, Scene, FASTEST};
use serde_json::{json, Value};

fn leak(s: &str) -> &'static str {
	Box::leak(s.to_string().into_boxed_str())
}

fn num(v: &Value, k: &str) -> f64 {
	v[k].as_f64().unwrap_or(0.0)
}

/// One scene of a job: the guide's own levels, the guide opened first, the overlay switch as asked.
fn scene(job: &Value, on: bool, secs: u32) -> Scene {
	let mut s = Scene::new(
		leak(job["faction"].as_str().unwrap()),
		leak(job["race"].as_str().unwrap()),
		leak(job["class"].as_str().unwrap_or("WARRIOR")),
		job["lo"].as_u64().unwrap() as u32,
		leak(job["id"].as_str().unwrap()),
	);
	s.seconds = secs;
	// "oneGuide": play the guide to its own end; else to the level after its last.
	if job["oneGuide"].as_bool().unwrap_or(false) {
		s.opts = "oneGuide = true,".into();
	} else {
		s.stop_level = job["hi"].as_u64().unwrap() as u32 + 1;
	}
	if job["fastest"].as_bool().unwrap_or(false) {
		s = s.with(FASTEST);
	}
	if !on {
		s = s.with(&[("fork.guideOrder", "false")]);
	}
	// A seed after the first starts somewhere else in the zone, as the campaign's seeds do.
	let seed = job["seed"].as_u64().unwrap_or(1);
	if seed > 1 {
		s.events = format!("{{ {{ at = 1, kind = \"shift\", yards = {}, angle = {} }}, }}", 100 + seed * 130 % 600, seed as f64 * 1.3);
	}
	s
}

#[test]
#[ignore = "probe"]
fn probe() {
	let jobs: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(std::env::var("SWEEP_JOBS").expect("SWEEP_JOBS")).unwrap()).unwrap();
	let secs: u32 = std::env::var("SWEEP_SECONDS").ok().and_then(|v| v.parse().ok()).unwrap_or(14400);
	let (part, parts) = std::env::var("SWEEP_PART").ok().and_then(|v| v.split_once('/').map(|(a, b)| (a.parse::<usize>().unwrap(), b.parse::<usize>().unwrap()))).unwrap_or((0, 1));
	for (i, job) in jobs.iter().enumerate() {
		if i % parts != part {
			continue;
		}
		let mut rows = Vec::new();
		let mut failed = false;
		// "arms": "on" plays only the run with the overlay on (the off run is the same for every tree).
		let only_on = job["arms"].as_str() == Some("on");
		for on in [false, true] {
			if only_on && !on {
				rows.push(Value::Null);
				continue;
			}
			let s = scene(job, on, secs);
			match std::panic::catch_unwind(|| play(&s)) {
				Ok(m) => rows.push(m),
				Err(_) => {
					failed = true;
					break;
				}
			}
		}
		let line = if failed {
			json!({ "job": job, "failed": true })
		} else {
			let (off, on) = (&rows[0], &rows[1]);
			let keep = |m: &Value| json!({ "seconds": num(m, "seconds"), "yards": num(m, "yards"), "level": num(m, "level"), "xp": num(m, "xp"), "stuck": !m["stuck"].is_null(), "endedBy": m["endedBy"], "buckets": m["buckets"], "reversals": num(m, "reversals") });
			if only_on {
				json!({ "job": job, "on": keep(on) })
			} else {
				json!({ "job": job, "off": keep(off), "on": keep(on), "delta": num(on, "seconds") - num(off, "seconds"), "dyards": num(on, "yards") - num(off, "yards") })
			}
		};
		eprintln!("SW {line}");
		if let Ok(path) = std::env::var("SWEEP_OUT") {
			use std::io::Write;
			let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
			writeln!(f, "{line}").unwrap();
		}
	}
}
