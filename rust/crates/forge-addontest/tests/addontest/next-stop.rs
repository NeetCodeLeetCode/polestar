//! ns.NextStop (addon/HopHopQuest/Core/NextStop.lua): ranks hubs, zones and dungeons by XP for each minute, trip and work
//! together. Plain numbers: finish the hub before leaving it (the next place must be 1.5 times as good), a dungeon only
//! for a group of 3 or a route that takes dungeons, the Hardcore filter forced. Real Core manifest, stub world.

use forge_addontest::{emitted, Addon, RunAddon, TEST_PACK, TEST_SOURCE};
use serde_json::{json, Value};

const HELPERS: &str = r#"
NS = HopHopQuest.NextStop
-- A place of one quest worth `xp` percent of a level for `secs` seconds of work, `trip` seconds away.
function place(id, kind, trip, xp, secs, extra)
	local q = { xp = xp, secs = secs, level = 20 }
	for k, v in pairs(extra or {}) do q[k] = v end
	return { id = id, kind = kind, name = id, tripSecs = trip, quests = { q } }
end
function ids(r)
	local out = {}
	for _, e in ipairs(r.ranked) do out[#out + 1] = e.place.id .. ":" .. e.reason end
	return table.concat(out, " ")
end
"#;

fn run(script: &str) -> Value {
	emitted(&RunAddon {
		stubs: vec!["stub_world.lua"],
		addons: vec![Addon::files("HopHopQuest", &["Core/Core.xml"])],
		script: [TEST_PACK, TEST_SOURCE, HELPERS, "stub.login()", script].join("\n"),
		..Default::default()
	})
	.remove(0)
}

#[test]
fn a_place_is_ranked_by_xp_for_each_minute_of_trip_and_work() {
	let out = run(r#"
		local near = place("near", "zone", 60, 10, 540)  -- 10 percent in 10 minutes
		local far = place("far", "zone", 600, 20, 600)   -- 20 percent in 20 minutes
		local r = NS.Rank({ level = 20 }, { far, near })
		emit({ order = ids(r), rate = r.top.rate, minutes = r.top.minutes })
		"#);
	assert_eq!(out["order"], "near:best far:next");
	assert_eq!(out["rate"], 1.0);
	assert_eq!(out["minutes"], 10.0);
}

#[test]
fn the_hub_is_finished_before_leaving_unless_the_next_place_is_50_percent_better() {
	let out = run(r#"
		local here = place("here", "hub", 0, 10, 600)           -- 1.00 for each minute
		local a = place("a", "zone", 0, 14.9, 600)               -- 1.49: not enough
		local b = place("b", "zone", 0, 15.0, 600)               -- 1.50: enough
		local r1 = NS.Rank({ level = 20, here = here }, { a })
		local r2 = NS.Rank({ level = 20, here = here }, { a, b })
		emit({ stay = ids(r1), leave = ids(r2), top = r2.top.place.id })
		"#);
	assert_eq!(out["stay"], "here:stay a:next");
	assert_eq!(out["leave"], "b:leave here:stay a:next");
	assert_eq!(out["top"], "b");
}

#[test]
fn a_far_place_must_pay_one_and_a_half_times_the_best_near_place() {
	let out = run(r#"
		local near = place("near", "hub", 120, 8, 360)           -- 8 minutes, 1.00 for each minute
		local short = place("far", "zone", 600, 29, 600)         -- 20 minutes, 1.45: not enough
		local enough = place("far", "zone", 600, 30, 600)        -- 20 minutes, 1.50: enough
		local r1 = NS.Rank({ level = 20 }, { short, near })
		local r2 = NS.Rank({ level = 20 }, { enough, near })
		local far = place("far2", "zone", 400, 3, 60)            -- 3 minutes of nothing near: no near place to weigh
		local r3 = NS.Rank({ level = 20 }, { far })
		emit({ short = r1.top.place.id, enough = r2.top.place.id, alone = r3.top.place.id })
		"#);
	assert_eq!(out, json!({ "short": "near", "enough": "far", "alone": "far2" }));
}

#[test]
fn a_hub_with_nothing_left_is_not_a_reason_to_stay() {
	let out = run(r#"
		local here = { id = "here", kind = "hub", tripSecs = 0, quests = { { xp = 0, secs = 60, level = 5 } } } -- grey
		local r = NS.Rank({ level = 20, here = here }, { place("next", "zone", 120, 5, 300) })
		emit({ order = ids(r), hasStay = r.stay ~= nil })
		"#);
	assert_eq!(out, json!({ "order": "next:best", "hasStay": false }));
}

#[test]
fn a_dungeon_needs_a_group_of_three_or_a_route_that_takes_dungeons() {
	let out = run(r#"
		local dungeon = place("dungeon", "dungeon", 300, 40, 1500)
		local zone = place("zone", "zone", 60, 3, 600)
		local function listed(state) return ids(NS.Rank(state, { zone, dungeon })) end
		emit({
			alone = listed({ level = 20, group = 1, dungeons = "skip" }),
			two = listed({ level = 20, group = 2, dungeons = "skip" }),
			three = listed({ level = 20, group = 3, dungeons = "skip" }),
			route = listed({ level = 20, group = 1, dungeons = "route" }),
		})
		"#);
	assert_eq!(out["alone"], "zone:best");
	assert_eq!(out["two"], "zone:best");
	assert_eq!(out["three"], "dungeon:best zone:next");
	assert_eq!(out["route"], "dungeon:best zone:next");
}

#[test]
fn hardcore_leaves_out_escorts_and_quests_over_two_levels_above_the_player() {
	let out = run(r#"
		local mixed = { id = "mixed", kind = "zone", tripSecs = 0, quests = {
			{ xp = 5, secs = 300, level = 20 },
			{ xp = 5, secs = 300, level = 22 },
			{ xp = 5, secs = 300, level = 23 },
			{ xp = 5, secs = 300, level = 20, escort = true },
		} }
		local normal = NS.Rank({ level = 20 }, { mixed }).top
		local hard = NS.Rank({ level = 20, hardcore = true }, { mixed }).top
		emit({ normal = normal.quests, normalXp = normal.xp, hard = hard.quests, hardXp = hard.xp })
		"#);
	assert_eq!(out, json!({ "normal": 4, "normalXp": 20, "hard": 2, "hardXp": 10 }));
}

#[test]
fn a_place_with_no_paying_quest_is_not_ranked_and_a_tie_goes_to_the_shorter_trip_then_the_id() {
	let out = run(r#"
		local empty = place("empty", "zone", 0, 0, 100)
		local b = place("b", "zone", 60, 6, 300)    -- 1 for each minute
		local a = place("a", "zone", 60, 6, 300)
		local c = place("c", "zone", 0, 6, 360)     -- 1 for each minute, no trip
		emit({ order = ids(NS.Rank({ level = 20 }, { b, empty, a, c })) })
		"#);
	assert_eq!(out["order"], "c:best a:next b:next");
}

#[test]
fn the_top_is_first_whatever_the_rank_of_staying() {
	let out = run(r#"
		local here = place("here", "hub", 0, 10, 600)
		local far = place("far", "zone", 60, 30, 540)
		local r = NS.Rank({ level = 20, here = here }, { far })
		emit({ first = r.ranked[1].place.id, top = r.top.place.id, stay = r.stay.place.id, reason = r.top.reason })
		"#);
	assert_eq!(out, json!({ "first": "far", "top": "far", "stay": "here", "reason": "leave" }));
}

#[test]
fn a_near_place_that_wins_over_a_far_best_has_its_own_reason() {
	let out = run(r#"
		local near = place("near", "hub", 120, 8, 360)           -- 8 minutes, 1.00 for each minute
		local far = place("far", "zone", 600, 29, 600)           -- 20 minutes, 1.45: the best rate, not 1.5 times
		local r = NS.Rank({ level = 20 }, { far, near })
		emit({ order = ids(r), best = r.ranked[2].rate })
		"#);
	assert_eq!(out["order"], "near:near far:next");
}

#[test]
fn another_zone_must_pay_one_and_a_half_times_the_zone_of_the_open_guide() {
	let out = run(r#"
		local function at(map, p) p.map = map return p end
		local own = at(1, place("own", "zone", 600, 10, 600))      -- 20 minutes, 0.50 for each minute
		local short = at(2, place("short", "zone", 600, 14, 600))  -- 0.70: under 0.75
		local enough = at(3, place("enough", "zone", 600, 15, 600)) -- 0.75: enough
		local function top(state, ...)
			local r = NS.Rank(state, { ... })
			return r.top.place.id .. ":" .. r.top.reason .. " | " .. ids(r)
		end
		emit({
			none = top({ level = 20 }, own, short),
			held = top({ level = 20, guideMap = 1 }, own, short),
			left = top({ level = 20, guideMap = 1 }, own, enough),
			ownBest = top({ level = 20, guideMap = 2 }, own, short),
			noPlace = top({ level = 20, guideMap = 9 }, own, short),
		})
		"#);
	assert_eq!(out["none"], "short:best | short:best own:next");
	assert_eq!(out["held"], "own:guide | own:guide short:next");
	assert_eq!(out["left"], "enough:best | enough:best own:next");
	assert_eq!(out["ownBest"], "short:best | short:best own:next", "the guide's zone is the best: the card works as before");
	assert_eq!(out["noPlace"], "short:best | short:best own:next", "no quest in the guide's zone: nothing to hold");
}

// The plan the player is on (Places.Plan: the open guide from its live step, the log's open quests here) counts as
// staying: nothing to pick up here is not nothing to do here. The numbers of the user's report of 2026-12-02: Orgrimmar
// at 1.37 a minute (its quests were a holiday's, and are out now) and Duskwood at 0.98, against a Barrens guide on pace
// with about 86% of a level left in 10 quests and its arrow 486 s away (about 1.9 a minute). Before, the ranking had no
// plan and "nothing is left to do here" sent the arrow away.
#[test]
fn the_guide_and_the_log_are_the_plan_another_place_must_beat_one_and_a_half_times() {
	let out = run(r#"
		local plan = { id = "plan", kind = "plan", tripSecs = 486, quests = { { xp = 86, secs = 2400, count = 10 } } }
		local org = place("orgrimmar", "zone", 264, 22.5, 720)
		local dusk = place("duskwood", "zone", 788, 83.2, 4320)
		local r = NS.Rank({ level = 29, plan = plan }, { org, dusk })
		local before = NS.Rank({ level = 29 }, { org, dusk })
		-- A place that pays 1.5 times the plan still wins.
		local rich = place("rich", "zone", 60, 60, 600)
		local r2 = NS.Rank({ level = 29, plan = plan }, { rich })
		-- An empty plan (a guide with nothing left, no log quests) is no reason to stay.
		local r3 = NS.Rank({ level = 29, plan = { id = "plan", kind = "plan", tripSecs = 0, quests = {} } }, { org })
		emit({ top = r.top.place.id, reason = r.top.reason, count = r.top.quests, before = before.top.place.id,
			rich = r2.top.place.id, richReason = r2.top.reason, empty = r3.top.place.id })
		"#);
	assert_eq!(out["top"], "plan", "{out}");
	assert_eq!(out["reason"], "stay", "{out}");
	assert_eq!(out["count"], 10, "the guide part counts its quests: {out}");
	assert_eq!(out["before"], "orgrimmar", "without the plan the far place won: {out}");
	assert_eq!(out["rich"], "rich", "{out}");
	assert_eq!(out["richReason"], "leave", "{out}");
	assert_eq!(out["empty"], "orgrimmar", "{out}");
}

// Past the open guide's top, the guide for the level (state.levelGuide) is weighed before any place in the world: a
// place must pay 1.5 times what that guide pays (NS.LEVEL), and the guide must clear staying as any place must. The
// numbers are the report's of 2026-12-02: Orgrimmar's festival hub against the level 29 Druid's plan.
#[test]
fn past_the_guides_top_the_guide_for_the_level_comes_before_any_place_in_the_world() {
	let out = run(r#"
		local level = { id = "guide:next", kind = "guide", tripSecs = 300, quests = { { xp = 12, secs = 240 }, { xp = 12, secs = 240 } } }
		local org = place("orgrimmar", "zone", 264, 22.5, 720)
		local r = NS.Rank({ level = 29, levelGuide = level }, { org })
		local rich = place("rich", "zone", 60, 60, 600)
		local r2 = NS.Rank({ level = 29, levelGuide = level }, { rich })
		-- A plan that pays as much keeps the player on it.
		local plan = { id = "plan", kind = "plan", tripSecs = 0, quests = { { xp = 20, secs = 600 } } }
		local r3 = NS.Rank({ level = 29, levelGuide = level, plan = plan }, { org })
		emit({ top = r.top.place.id, reason = r.top.reason, rich = r2.top.place.id, richReason = r2.top.reason,
			stays = r3.top.place.id, staysReason = r3.top.reason })
		"#);
	assert_eq!(out["top"], "guide:next", "{out}");
	assert_eq!(out["reason"], "level", "{out}");
	assert_eq!(out["rich"], "rich", "a place that pays 1.5 times the guide still wins: {out}");
	assert_eq!(out["richReason"], "best", "{out}");
	assert_eq!(out["stays"], "plan", "{out}");
	assert_eq!(out["staysReason"], "stay", "{out}");
}
