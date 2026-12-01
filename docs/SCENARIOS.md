# Scenario tests

A scenario test plays an evening of play against the real route code and checks rules on every second. A simulated player follows the arrow while timed events happen. After each tick the kit records a frame and runs every rule on it. A rule that breaks names the second and prints the frames around it.

The bench ([BENCH.md](BENCH.md)) measures time and XP over whole runs. A scenario test looks for faults that a run total hides, such as a line let go while the player stands at it.

## Files

| File | What it holds |
|---|---|
| `tests/lua/scenario.lua` | The kit: events, the follow-the-arrow player, the frame recorder, `SCN.play`, `SCN.fuzz`, `SCN.check`. |
| `tests/lua/scenario_rules.lua` | The rules. One `SCN.rule(name, doc, fn)` each. |
| `rust/crates/forge-addontest/src/scenario.rs` | The Rust side: the world, the test guides, `play`, `played`, `check`. |
| `rust/crates/forge-addontest/tests/addontest/scenario-routes.rs` | The scenarios and the tests of the rules. |
| `tools/lib/report-rules.js`, `tools/check-report.js` | The rules a pasted routing report can show. |

The tests run with the other addon tests: `cd rust && cargo test -p forge-addontest --test addontest scenario_routes`.

## Rules

| Rule | The promise |
|---|---|
| `no-release-at-target` | The arrow does not hand a held line back while the player is on its ground and its work is open. |
| `no-flip-flop` | The arrow does not go to A, B, A within 30 seconds unless work ended or the player left the arrow. |
| `strip-follows-held-line` | While the arrow holds a line big enough for the strip, the Route now strip shows. |
| `no-new-line-while-blocked` | The arrow takes no line while the player is dead, in an instance, on a timed quest or hearthing. |
| `skipped-line-stays-gone` | A line skipped for good is never held again. |
| `arrow-target-visible` (pending) | Whenever the arrow leads to a line it took, the strip says where. It stays pending until the fix lands. |

A pending rule runs only in a test that names it, so the default set stays green.

## Add a rule

1. Add `SCN.rule("name", "the promise", function(f, h, S) ... end)` to `tests/lua/scenario_rules.lua`. The function returns a message when frame `f` breaks the rule.
2. Add two tests in the `rules` module of `scenario-routes.rs`: one frame list that breaks the rule and one near it that does not.
3. If a field is missing from the frame, add it in `sample` in `tests/lua/scenario.lua`.

Every scenario and every random evening checks the new rule at once.

## Add a scenario

1. Pick a guide: `on_the_way_guide`, `off_the_way_guide` or `camp_guide` in `scenario.rs`, or write one.
2. List the events as Lua. Each has `at` seconds and a `kind`: `fight`, `die`, `revive`, `fly`, `wander`, `stand`, `progress`, `finish`, `abandon`, `skip`, `set` or `call`. An event with `when = "near-held"` waits until the arrow holds a line and the player is within 15 yards of it.
3. Call `played(guide, setup, "events = ...", seconds)`. Assert that `broke` is empty and that `stats` shows the play was not empty (a line was held, the strip showed).

## Random evenings

`SCN.fuzz(seed, options)` makes a list of events from a seed. The same seed gives the same list. A failure prints the seed and the events, so the evening can be played again. To search more seeds, raise the range in `random_evenings_break_no_rule`.

## Reports

`node tools/check-report.js report.txt` checks a pasted routing report against the rules that a report can show. The report keeps the last 16 arrow changes, so it can show a flip and a quick walk away. It cannot show where the player stood. Add a fixture to `tests/fixtures/routing-reports/` and a test to `tests/report-rules.test.js` for each new report fault.

## Not covered yet

- Free mode and its sync quest mode: they need the codex fixture of `free-mode.rs`.
- Cards (Next stop, Route advice) and toasts: the scenario world loads the window but a rule for them needs a frame field for each card.
- Hardcore: set `C_GameRules.IsHardcoreActive` in `setup` and add a rule for the reroute limits.
