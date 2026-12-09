# Where the time of a simulated run goes

The scenario simulator plays a shipped guide with a player that follows only the arrow
(`tests/lua/arrow_player.lua`, run by `rust/crates/forge-addontest/tests/addontest/engine-scenarios.rs`).
The player has a clock. Every second of that clock goes into exactly one bucket, so the buckets of a run add up to
its time. `tools/sim-time.js` sums the buckets of many runs into one table for each arm.

## Run a full run and read the table

A campaign plays each character twice: arm D follows the guide's order, arm F turns on Fastest XP.

1. Build the tests once: `cargo test --release -p forge-addontest --test addontest --no-run` (in `rust/`).
2. Play one character from level 1 to 60:
   `SCENARIO_ONLY=orc-warrior-1 SCENARIO_SEEDS=1-1 SCENARIO_LEVEL=60 SCENARIO_SECONDS=1500000 SCENARIO_OUT=runs.jsonl cargo test --release -p forge-addontest --test addontest engine_scenarios::campaign -- --ignored --exact --nocapture`
3. Print the table: `node tools/sim-time.js runs.jsonl`.

A D and F pair to level 60 takes about 5 minutes on one core.
The Lua files are read from the checkout of the current folder when a run starts.
If you edit the Lua while runs are going, start the runs from a copy of `addon/` and `tests/lua/`.

`SCENARIO_MOUNT=0` plays without the mount at level 40.
`SIM_BIND_BACK=1` turns on the bind-back experiment (below).
`SIM_SLOW_FACTOR=<n>` sets what a quest of the slow list costs, in times its work (3 by default, an assumption). The skip setting's gain depends on it, so a claim about the skips names the factor it was measured at.
`--by name` adds one table for each character, and `--md out.md` writes the tables to a file.

## The buckets

| Bucket | What it counts |
|---|---|
| `walk.accept`, `walk.work`, `walk.turnin`, `walk.service`, `walk.travel`, `walk.other` | Walking, by the kind of goal the leg goes to. |
| `work` | Quest work at the place: kills, loot, objects, items used. |
| `work.slow` | The extra time of a quest on the slow list (`data/codex/slow-quests.json`). |
| `gate` | Grinding at a level step until the level is reached. |
| `wait` | Grinding when the arrow has nothing to show. |
| `talk.accept`, `talk.turnin` | Talking to a quest giver. |
| `service.<goal>` | Vendors, trainers, the inn and flight masters. |
| `flight`, `boat`, `jump`, `hearth`, `travel.act` | Flights, boats and zeppelins, other continent jumps, the Hearthstone. |
| `wait.hearth` | Waiting for the Hearthstone cooldown before a hearth goal. |
| `deathskip` | A death on purpose that moves the player to the Spirit Healer. |
| `event.<kind>` | Scenario events: deaths, wandering off, time away. |
| `engine` | Engine ticks and goals that are ticked off by hand. |

## The overlays

An overlay counts seconds that are also in a bucket, so it does not add to 100%.

A leg goes back when it ends within 100 yards of a place where the player did a goal and then left.
The player left a place when a later arrival was more than 600 yards from it.
The walking of these legs is `back`, split by the leg's goal kind in `backBy`.
`legHist` and `backHist` split the walking by how long one leg took: under 1 minute, 1 to 3, 3 to 6, and 6 or more.

A pass is a goal of the open guide that the player walks within 50 yards of and leaves open.
The goal counts when the player can do it at that moment: an accept with its prerequisites met, open work of a quest
in the log, or the hand-in of a finished quest.
The goal that the arrow leads to does not count.
It becomes a pass when the player is 600 yards away and the goal is still open (`passes`, `passesBy`).
When the arrow later leads back to it, the walking of that leg is `passBack`, and the count of those legs is
`passBackLegs`. `passedNever` counts the passes that the player never came back for.
`passBack` is an upper bound of the time that the passes cost, because part of the walk can be on the way to other goals.

## The cost model

The costs are the priors of Forge's time model ([forge/model.md](forge/model.md)).

| Item | Cost |
|---|---|
| One kill | 11 seconds at level 1 to 30 seconds at level 60, more for a higher mob |
| Talk, object | 6 seconds, 8 seconds |
| Trainer, vendor | 60 seconds, 25 seconds |
| A kill in a small camp | the kill time plus the extra walk of the camp model (below) |
| Grinding at a gate | the kill time divided by 0.7 |
| Walking | the straight line times 1.3, at 7 yards a second, 60% faster when mounted at level 40 |
| Flight, boat, zeppelin, Hearthstone, class teleport | the travel planner's own seconds (below) |

### Camp size

The addon, the camp sim (`tools/camp-sim`) and this simulator read one camp model, `addon/HopHopQuest/Core/Course/CampModel.lua`.
The addon prices the work of every planner with it (`Own.workSecs`): the arrow's side work, the step reorder and the Still to do verdict.
Guide work that the arrow takes early costs only the walk its camp adds over the guide's own camp.
It holds the respawn time, the share of mobs other players took, and the camp size in yards.
The camp of a kill goal is the sum of `n` of the goal's spots within 150 yards of the player.
Alternative spots count too, because their mobs are real.
Kills of the same mobs there in the last respawn time make the camp smaller.
In a camp of 12 spawns or more, a kill costs the kill time above.
In a smaller camp, each kill adds a walk of 660 yards divided by the square root of the spawns, less the walk of a 12-spawn camp.
`node tools/camp-sim/model-check.js` fits the 660 yards to the camp sim and prints both prices by camp size.
`SIM_CAMP_MODEL=0` turns the camp model off: every camp then costs the kill time above.

The simulator travels with the addon's travel planner (`addon/HopHopQuest/Nav/`), the planner of the game.
At each new leg the player asks it for the route to the arrow's place and rides what it leads.
The player gives the planner what a character has:

- The Hearthstone in the bags, with a cooldown of 1 hour that each cast starts.
- The bind location: the inn of the last `sethome`, or `bound` for a returning character.
- The flight masters learned: `known`, each `getfp` and each `fly` step. A path the player lacks costs a walk to its master.
- The travel spells of the class at the level: Teleport: Moonglade (druid, 10), the faction's three city teleports
  (mage, 20, with `runes` Runes of Teleportation, 20 by default), Astral Recall (shaman, 30, cooldown 15 minutes).

`tests/lua/sim_travel.lua` holds only the travel data it reads (zones, inns, flight masters) and the spell book.
Where the planner holds no route (a zone the travel data does not join), the player jumps for 1 to 5 minutes.

## Experiments

With `SIM_BIND_BACK=1`, the player binds the Hearthstone at an inn when two or more quests in the log are handed in
within 250 yards of it. The travel planner then uses the Hearthstone for the trip back.

## Limits

- Quest XP is the simulator's own formula, the same in every run. A difference between two arms comes from the route.
- The kill XP of quest work comes kill by kill while the work runs. If the run's time ends during the work, the run counts only the kills done by then (`xpCut` holds the rest).
- Kills count as progress for the stuck check. A long work in a small camp is not stuck.
- A `fly` step teaches the player the flight path. The planner then picks the ride on the next leg, as it does in the game.
- The spell book is by class and level only: no talent, no quest the spell needs.
- The player kills nothing on the way, and dies only in a scenario with deaths.
- The simulator hours are lower than Forge's hours for the same guides. Compare arms with each other, not with Forge.
- A run stops as stuck after 900 seconds with no XP, hand-in, step change or new guide.
  Walking counts as progress, but not after more than 10 reversals between two goals.
