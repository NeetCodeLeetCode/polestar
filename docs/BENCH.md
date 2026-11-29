# Routing benchmark

The routing benchmark plays a fixed set of simulated runs. Every build plays the same set, so two builds compare on one ruler. Use it to see what a routing change does before the change is built, and to see what a pull request did to the route.

The runs come from the scenario simulator: a player that follows only the arrow plays the shipped guides on the stub world ([SIM-TIME.md](SIM-TIME.md) explains the clock and the cost model). The benchmark adds the fixed set, the saved baseline and the commands below. It changes nothing in the addon.

## The set

| Kind | Characters | Plays to |
|---|---|---|
| fresh | the 8 level 1 starts of `CHARS` in `engine-scenarios.rs` | level 10 |
| mid | `orc-shaman-12`, `troll-hunter-22`, `undead-warlock-33`, `orc-rogue-52` | 2 hours of play |
| returning | `gnome-warlock-34`, `undead-mage-34`, `tauren-druid-21`, `orc-warrior-30` | 3 levels on |

Each character plays on seeds 1 to 3, in three modes:

- D: the guide's order.
- F: Fastest XP.
- L: Fastest XP with Live order (`fork.liveOrder`).

A level takes hours in a deep guide, so a mid run plays 7200 seconds and is judged by its XP. A fresh run has the same limit. If a run does not reach its level by then, its row says `reached: false`. The compare then uses the XP at the end in place of the time.

A returning start plays from a saved snapshot in `tests/fixtures/bench/snaps/`, so every build plays the same start. A snapshot holds the state of a character at its level: done quests, the quest log, flight masters, the bound inn and the place. If the guides change a lot, delete the snapshots and play the set again to make new ones. Then save a new baseline.

## Commands

All commands run from the repository root. `run` and `baseline` need the Rust toolchain.

1. Play the set: `node tools/bench.js run --out head.jsonl`
2. Compare with the baseline: `node tools/bench.js compare tests/fixtures/bench/baseline.json head.jsonl`
3. Save a new baseline: `node tools/bench.js baseline head.jsonl`
4. Try a setting before any code exists: `node tools/bench.js whatif --set behavior.whileHereAim=true`
5. Find where two builds part ways: `node tools/bench.js diverge a.jsonl b.jsonl --name orc-warrior-1 --arm F`

`run` takes these options. Each has a default.

| Option | What it does |
|---|---|
| `--seeds 1-3` | The seeds to play. |
| `--arms D,F,L` | The modes to play. |
| `--kinds fresh,mid,returning` | The kinds to play. |
| `--only NAME` | Only the characters whose name holds NAME. A comma separates names. |
| `--jobs N` | Runs at the same time. The default is the cores, at most 4. |
| `--trace` | Keep the arrow log of every run, for `diverge`. |
| `--lua LUA` | Lua that runs after each mode's settings. |
| `--bin PATH --cwd DIR` | Play a built test binary in the checkout DIR. |

The runs are deterministic. A second run of one scenario gives the same row, apart from `cpuMax` and `mem`. The test `a_bench_run_repeats_and_has_its_fields` holds this.

## Read the table

`compare` prints one table for each mode and one for each scenario. A number is the time to the target level, head over base. A positive number is slower. A scenario is the median of its seeds, and the range of the seeds is in brackets.

A small change can move one scenario by 5% or more, because one different choice sends the run down another path. Judge a change by the median of a mode, not by one scenario.

`compare` warns when the median of a mode is more than 0.5% slower, or when a scenario is more than 3% slower. Change the limits with `--median` and `--scenario`.

`compare` fails (exit code 1) when the head breaks a rule that the base kept: a stuck player, a rule break, or more than one arrow reversal.

The simulator has its own XP formula and the Forge cost priors, and its hours are lower than real hours. Compare builds with each other. Do not read a number as real play time.

## What if

`whatif` plays the set with settings changed and compares it with the baseline. Each `--set key=value` becomes `Polestar.Set` after the mode's own settings. Use `--lua` for anything else, such as a change to a constant. Use `--arms F` or `--only` to play less. The compare then covers only what was played.

## First divergence

`diverge` reads the arrow log of two runs that `run --trace` made. The arrow log holds each change of the arrow with its time, step, goal, quest, who set it and why (`Course.Head`, `RoutingState`). `diverge` prints the first change that the two runs do not share, with the reasons of both, and the time of each level after it. Use `--arm-b` to compare two modes of one file.

## The baseline

`tests/fixtures/bench/baseline.json` holds one line for each run: the plain numbers of the row. A pull request that means to change routing updates it with `node tools/bench.js baseline`. The change then shows in the review.

Save a new baseline after a change to `tests/lua/arrow_player.lua` or to the cost model. Those change every run.

## CI

`.github/workflows/bench.yml` plays the set on a pull request that changes the routing code, and on request (`gh workflow run bench.yml --ref <branch> -f base=next`). It writes the table to the run's summary and posts nothing. With `base`, it plays the base too and compares the two. It fails only when the head breaks a rule that the base kept. It keeps the runs for 7 days as an artifact, with their arrow logs, for `diverge`.
