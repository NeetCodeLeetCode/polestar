# Routing benchmark

The routing benchmark plays a fixed set of simulated runs. Every build plays the same set, so two builds compare on one ruler. Use it to see what a routing change does before the change is built, and to see what a pull request did to the route.

The runs come from the scenario simulator: a player that follows only the arrow plays the shipped guides on the stub world ([SIM-TIME.md](SIM-TIME.md) explains the clock and the cost model). The benchmark adds the fixed set, the saved baseline and the commands below. It changes nothing in the addon.

## The set

| Kind | Characters | Plays to |
|---|---|---|
| fresh | the 8 level 1 starts of `CHARS` in `engine-scenarios.rs` | level 10 |
| mid | `orc-shaman-12`, `troll-hunter-22`, `undead-warlock-33`, `orc-rogue-52` | 2 hours of play |
| returning | `gnome-warlock-34`, `undead-mage-34`, `tauren-druid-21`, `orc-warrior-30` | 3 levels on |

Each character plays on seeds 1 to 3, in these modes:

- D: the guide's order, with the fork's switches at their defaults.
- F: Fastest XP.
- L: Fastest XP with Live order (`fork.liveOrder`).
- O: every switch of the My features page off, as upstream acts (`Fork.AllOff`). A returning start has no saved settings at the login, so mode O turns the switches off in the world setup, before the login.
- UD: upstream's own addon (see Scorecard). Upstream has no Fastest XP, step reorder or Live order, so it has one mode.

A pull request plays D, F and L. The baseline also holds O and UD.

A level takes hours in a deep guide, so a mid run plays 7200 seconds and is judged by its XP. A fresh run has the same limit. If a run does not reach its level by then, its row says `reached: false`. The compare then uses the XP at the end in place of the time.

A returning start plays from a saved snapshot in `tests/fixtures/bench/snaps/`, so every build plays the same start. A snapshot holds the state of a character at its level: done quests, the quest log, flight masters, the bound inn and the place. If the guides change a lot, delete the snapshots and play the set again to make new ones. Then save a new baseline.

## Commands

All commands run from the repository root. `run` and `baseline` need the Rust toolchain.

1. Play the set: `node tools/bench.js run --out head.jsonl`
2. Compare with the baseline: `node tools/bench.js compare tests/fixtures/bench/baseline.json head.jsonl`
3. Play the fork against upstream: `node tools/bench.js scorecard --out all.jsonl`
4. Save a new baseline from a scorecard run: `node tools/bench.js baseline all.jsonl`
5. Try a setting before any code exists: `node tools/bench.js whatif --set behavior.whileHereAim=true`
   To try the aim planner's bar: `node tools/bench.js whatif --arms F --lua "HopHopQuest.Engine.AimBar(1.5)"` (percent of a level for each minute; the default is 3).
6. Find where two builds part ways: `node tools/bench.js diverge a.jsonl b.jsonl --name orc-warrior-1 --arm F`

`run` takes these options. Each has a default.

| Option | What it does |
|---|---|
| `--seeds 1-3` | The seeds to play. |
| `--arms D,F,L` | The modes to play (D, F, L or O). |
| `--kinds fresh,mid,returning` | The kinds to play. |
| `--only NAME` | Only the characters with this exact name. A comma separates names. |
| `--jobs N` | Runs at the same time. The default is the cores, at most 4. |
| `--trace` | Keep the arrow log of every run, for `diverge`. |
| `--lua LUA` | Lua that runs after each mode's settings. |
| `--bin PATH --cwd DIR` | Play a built test binary in the checkout DIR. |

The runs are deterministic. A second run of one scenario gives the same row, apart from `cpuMax` and `mem`. The test `a_bench_run_repeats_and_has_its_fields` holds this.

## Read the table

`compare` prints one table for each mode and one for each scenario. A number is the time to the target level, head over base. A positive number is slower. A scenario is the median of its seeds, and the range of the seeds is in brackets.

A small change can move one scenario by 5% or more, because one different choice sends the run down another path. Judge a change by the median of a mode, not by one scenario.

`compare` warns when the median of a mode is more than 0.5% slower, or when a scenario is more than 3% slower. Change the limits with `--median` and `--scenario`.

`compare` fails (exit code 1) when:

- the head breaks a rule more than the base did: a stuck player, a rule break, or more than one arrow reversal;
- the head has no runs;
- the base has a run in a mode the head played, and the head has not. `--allow-missing` only lists it.

A run that reached its level against one that did not is judged by the seconds, so a head that never reaches the level shows as many times slower. Two runs that both did not reach it are judged by their XP.

The simulator has its own XP formula and the Forge cost priors, and its hours are lower than real hours. Compare builds with each other. Do not read a number as real play time.

## Scorecard

`scorecard` answers whether the fork is better than upstream. It plays the fork's modes (D, F, L, O) and upstream's own addon (UD) on the same scenarios, then prints the fork against upstream, in total and for each kind.

Upstream is the commit of `fitzforge/polestar` `next` that the fork last merged. It is pinned in `tests/fixtures/bench/upstream.txt`. Change the pin when a newer upstream commit is merged. The scorecard makes a checkout of the current commit, puts upstream's `addon/` into it, and copies this checkout's `tests/lua/` over it. The only difference between the two sides is then the addon (and its guides).

The row "every switch off against upstream" is the check on the switches: with every switch off, the fork must play as upstream does. A number other than +0.0% means that a fork change is not behind a switch, or that the guides differ. Use `diverge` with `--arm UD --arm-b O` on a run made with `--trace` to see the first place they part ways.

`baseline` also writes `tests/fixtures/bench/scorecard.md`, the scorecard of the saved runs, so the comparison with upstream stays in the repository.

## Replay

`replay-report.js` plays a pasted routing report in the simulator: the character as the report found it, on the build you have checked out.

```
node tools/replay-report.js report.txt [--arms D,F,L,O] [--open own|login] [--bin PATH] [--out rows.jsonl] [--start start.json]
```

The tool reads the report with the reader of `score-report.js` (`tools/lib/routing-report.js`). The start holds the race, class and level, the share of the level bar, the finished quests, the quest log, the guide and the place. It plays each mode, prints the time to 3 levels on with the first divergence from the guide's order, and lists what the report could not say.

- A report that has no "Finished quests" line cannot be replayed: the tool says so. Builds from the report line onward have it.
- A quest log line holds one count for each quest, so the replay gives each quest one objective.
- A report has no hearthstone inn, flight masters or items. The replay starts without them.
- `--open own` keeps the guide that the report names. `--open login` plays the guide that the login picks.
- The start is one character, so the replay plays one seed.
- The replay file is the same file `engine-bench.rs` reads from `BENCH_REPLAY`.

## Every saved report

`replay-fixtures.js` plays each saved routing report that holds a start (`tests/fixtures/routing-reports/` and `tests/fixtures/replay/`) as `replay-report.js` does, in the modes D and F, and prints one table.

```
node tools/replay-fixtures.js [--bin PATH --cwd DIR] [--arms D,F] [--dir DIR] [--md table.md]
```

The tool fails (exit code 1) when a play is stuck, breaks a scenario rule or reverses the arrow more than once. The times are in the table and never fail the tool: one start moves a few percent by chance, and a report in a short side guide (the Cozy Sleeping Bag chain) ends without the level. A report with no start is listed as not replayed. `bench.yml` runs the tool after the set. A new saved report from a build with the "Finished quests" line joins the check by being put in the folder.

## What if

`whatif` plays the set with settings changed and compares it with the baseline. Each `--set key=value` becomes `HopHopQuest.Set` after the mode's own settings. Use `--lua` for anything else, such as a change to a constant. Use `--arms F` or `--only` to play less. The compare then covers only what was played.

## With and without a lever group

`SCENARIO_WITHOUT=aim` plays the mode with the arrow's takes ("Take nearby objectives") put back to the default. The other groups are `here`, `reorder`, `reorderXp`, `skips`, `automation`, `travel` and `deathskips`. Play to each start's target level, with `SCENARIO_SECONDS=40000` and no `SCENARIO_LEVEL`. Compare the seconds to the level, not the XP in a fixed window: a window ends before a late hand-in pays. Leave out the seconds of the random events (the `event` buckets), because a run that finishes sooner meets fewer of them. `engine_scenarios::probe_one` plays one run whole with `SCENARIO_WITHOUT`, `SCENARIO_LOG=1` (the arrow log) and `SCENARIO_OUT=<file>`.

## First divergence

`diverge` reads the arrow log of two runs that `run --trace` made. A log keeps 5000 changes; a run with more says so. The arrow log holds each change of the arrow with its time, step, goal, quest, who set it and why (`Course.Head`, `RoutingState`). `diverge` prints the first change that the two runs do not share, with the reasons of both, and the time of each level after it. Use `--arm-b` to compare two modes of one file.

## The baseline

`tests/fixtures/bench/baseline.json` holds one line for each run: the plain numbers of the row. A pull request that means to change routing updates it with `node tools/bench.js baseline`. The change then shows in the review.

Save a new baseline after a change to `tests/lua/arrow_player.lua` or to the cost model. Those change every run.

## CI

`.github/workflows/bench.yml` plays the set on a pull request that changes the routing code, and on request (`gh workflow run bench.yml --ref <branch> -f base=next`). It writes the table to the run's summary and posts nothing. With `base`, it plays the base too, with the head's player and stubs, and compares the two. It fails only when the head breaks a rule that the base kept. It keeps the runs for 7 days as an artifact, with their arrow logs, for `diverge`.
