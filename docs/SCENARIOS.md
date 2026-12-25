# Scenario tests

A scenario test plays an evening of play against the real route code and checks rules on every second. A simulated player follows the arrow while timed events happen. After each tick the kit records a frame and runs every rule on it. A rule that breaks names the second and prints the frames around it.

The bench ([BENCH.md](BENCH.md)) measures time and XP over whole runs. A scenario test looks for faults that a run total hides, such as a line let go while the player stands at it.

## Files

| File | What it holds |
|---|---|
| `tests/lua/scenario.lua` | The kit: events, the follow-the-arrow player, the frame recorder, `SCN.play`, `SCN.fuzz`, `SCN.check`. |
| `tests/lua/scenario_rules.lua` | The rules. One `SCN.rule(name, doc, fn)` each. |
| `rust/crates/forge-addontest/src/scenario.rs` | The Rust side: the world, the test guides, `play`, `played`, `check`. |
| `rust/crates/forge-addontest/tests/addontest/scenario-*.rs` | The scenarios and the tests of the rules: `routes`, `cards`, `hardcore`, `free` and `advice`. |
| `rust/crates/forge-addontest/tests/addontest/dungeons-pickup.rs` (`random_evenings_with_a_pick_up_guide_...`) | Random evenings with a dungeon pick-up guide. After each act it checks that no tab is open twice, the active guide has a tab, the step is in range, a guide never steps back, and no dungeon card comes up while the player is busy. It reads `SCENARIO_SEEDS`, `SCENARIO_SCALE` and `SCENARIO_KEEP_GOING`. |
| `tools/lib/report-rules.js`, `tools/check-report.js` | The rules a pasted routing report can show. |

The tests run with the other addon tests: `cd rust && cargo test -p forge-addontest --test addontest scenario_routes`.

## Rules

| Rule | The promise |
|---|---|
| `no-release-at-target` | The arrow does not hand a held line back while the player is on its ground and its work is open. A camp the arrow left as cleared (`Engine.SpotLeft`) is no ground, and a line of the step on screen is the guide's own stop. |
| `reorder-keeps-the-step-at-work` | The step reorder does not hand its shown step back for a walk away while the player stands at one of the step's open goals. |
| `reorder-owns-only-what-it-shows` | A step the player went back from by hand is rested by the step reorder, so its lines are not the reorder's: the arrow does not hold one back as the reorder's own (`Own.orderLetGo`, `Plan.loose`). A walk away is no such word. The report rule of the same name reads a pasted report. |
| `reorder-view-holds` | The step the step reorder says it shows is the step on screen. A placement in play (a zone event) keeps the reorder's step, and the player's own Sync hands it back with the reorder's record. |
| `no-flip-flop` | The arrow does not go to A, B, A within 30 seconds unless work ended or the player left the arrow. |
| `no-new-line-while-blocked` | The arrow takes no line while the player is dead, in an instance, on a timed quest or hearthing. |
| `skipped-line-stays-gone` | A line skipped for good is never held again. |
| `click-holds` | After the player clicks the guide's goal while the arrow holds a line, the arrow does not take that line again until the live step changes. |
| `no-card-while-busy` | No card on the guide window and no trip by itself starts while the player is in combat, dead, in an instance or on a flight. The class quest heads-up counts too. |
| `group-wait-holds` | While the group waits on the live step for a party member (`Engine.GroupWaits`), the step on screen is the live step, the arrow holds no line and no planner moves the arrow, the step or a trip. One rule, `Engine.Busy`'s `group wait`, holds the step reorder, the arrow that takes objectives and the trips. The `party` event adds a member (`tests/lua/stub_party.lua`). |
| `party-one-route` | With a party member nearby and `fork.partyOneRoute` on (`PartyRoute.Together`), the step reorder shows no step of its own and the arrow holds no line of a quest that no member nearby has (pick-ups excepted). |
| `party-line-holds` | A line the arrow took with a party member nearby, done for the player, holds the group (`Own.partyLineWaits`) while that member still needs its quest, until they are done, the quest is handed in or the player goes on without them (`S.goneOn`). |
| `party-rows-say-the-party` | A row of the On the way list whose quest a party member nearby has carries the party's counts under it (`UI.HereParty`). |
| `party-panel-says-the-wait` | A party member the group waits for on an On the way line (`Engine.PartyLineGoals`) has that line's count in their row of the party panel (`Party.Roster`, `Engine.PartyLineViews`). |
| `party-follow-waits` | While the player's guide follows a party member's (`PartyLink.Follows`, `fork.partyLink`), the member's guide never opens in theirs while the player fights, is dead or flies. A guide the player opens by hand (the `guide` event) holds until the member's guide changes. |
| `only-hand-skips-ignore` | No step becomes the player's own skip (`Engine.SkippedSteps`) unless the player just acted. The party's sync and follow pass steps for the route (`Engine.SkipUpTo` with `"party"`), so their work comes back on the way. |
| `no-planner-move-in-combat` | No planner moves the arrow, the step on screen or a trip while the player is in a fight. |
| `no-card-over-card` | A card on the guide window never replaces another card that is still up. |
| `back-holds` | After the player presses Back to the guide, no trip by itself and no Next stop card start until a new level or map. |
| `no-closed-giver` | The place that the Next stop card or trip names never counts a holiday quest, a quest not seen on Forever yet, or a quest left untaken at its giver at this level. |
| `no-dungeon-quest-as-field-work` | The hub or zone that the Next stop card or trip names never counts a quest only a dungeon run finishes (`Lookup.DungeonOwn`). One rule, `Lookup.FieldBlock`, answers for Next stop's places and Free mode's zone hint. The dungeon places count these quests, for a group. |
| `level-guide-first` | Past the open guide's top level, the Next stop card or trip names a place in the world only when it pays 1.5 times the guide for the level. |
| `no-offer-before-prerequisite` | No dungeon pick-up row of the On the way list or While you're here offers a quest to take that the character cannot take now: a prerequisite not handed in (one in the log counts as not handed in), the other side, race or class, or a holiday's. One rule, `Lookup.OfferBlock`, answers for Next stop's places and the dungeon pick-ups. The report rule of the same name reads a pasted report. |
| `off-guide-pick-ignored` | With Autopilot on, no line of the On the way list (hidden rows too) and no line the arrow holds is the work of a quest that no guide of the route plans. One rule, `Core/OffGuide.lua`, answers: a quest the route hands in (this guide, a later guide, another tab), one a step of the guide names, a pinned one, a dungeon's, and one HopHopQuest offered itself (`AcceptAllow.Offered`) are planned (`RoutePlan.Planned`: with a lookup, class, profession or dungeon guide open the route is the guide for the level and its later guides; a step that cannot hold now plans nothing). The report rule `autopilot-ignores-unplanned-picks` reads a pasted report. |
| `accept-names-held-question` | A step that lists a quest's accept and waits for the player's answer to a group or dungeon question holds that accept, and every reason says so. One rule, `Own.stepHolds`, serves Automation, the While-you're-here lines and `Engine.AcceptHeld`. The refusal reads "held at step N", never "another giver or before this step". The report rule `auto-accept-names-held-question` reads a pasted report. |
| `trip-quests-accepted` | A trip to a giver (a Next stop pick-up stop, "Show me") for quests: auto-accept takes each quest the trip came for at that giver, when the one offer rule (`Lookup.OfferBlock`) allows it. One accept allow list (`Core/AcceptAllow.lua`) holds what every feature sent the player for. The report rule `auto-accept-takes-trip-quest` reads a pasted report. |
| `near-accept-not-level-capped` | An accept the loaded guide lists in its next five steps is taken at its giver's window whatever its quest level (the quest's own level need still holds): the guide takes it there in a moment, at the same level. A quest further on, or one no step lists, keeps the `HERE_ABOVE` cap (`Own.aheadOk`, `taking`). |
| `autopilot-asks-nothing` | With Autopilot's hands off, the On the way toast and the cards that ask the player to choose stay quiet. A Hardcore character keeps the card. |
| `bank-notice-quiet` | The bank notice (`docs/BANK-WARN.md`) never shows while the player is in combat, dead, in an instance or on a flight, nor with Autopilot on. |
| `bank-notice-once` | The bank notice never names an item twice unless the bank held none of it in between. |
| `reroute-clears-the-bar` | A card or trip names another place only when it pays 1.5 times what staying pays, and another zone only when it pays 1.5 times the open guide's own zone. |
| `hardcore-no-trip-by-itself` | A Hardcore character is never sent on a trip by itself. |
| `hardcore-no-deathskip` | The arrow never leads a Hardcore character to a `die` goal. |
| `hardcore-no-high-quests` | A Hardcore character's Next stop ranking counts no escort and no quest more than 2 levels above the player. |
| `free-leaves-out-quests` | Free mode's arrow never leads to a quest the player left out. |
| `free-pin-first` | A pinned quest in the log is the quest Free mode's arrow leads to. |
| `free-arrow-in-log` | Free mode's arrow never leads to a quest that is not in the log. |
| `route-advice-pace` | Route advice cards come at least 10 minutes apart and at most 2 in any hour, a reload of the interface included. |
| `route-advice-once-per-level` | Route advice tells a quest once for each level of the player, whatever the verdict. |
| `route-advice-keep-is-kept` | A quest the player chose Keep it for is never advised again. |
| `route-advice-spares-finished-fresh-and-mostly-done` | Route advice never tells the player to abandon a finished quest, a quest taken in the last 10 minutes or a quest more than half done. |
| `route-advice-acts-only-when-told` | While a Route advice card is up, no quest leaves the log unless the player abandoned or finished it. |

| `no-quick-line-release` | The arrow does not let go of a line in the 3 seconds after it took it while its work is open, the live step is the same and the player did nothing. |
| `no-refusal-storm` | A planner does not ask the Course again and again while another planner holds the arrow: three refusals of one planner by the same holder in 10 seconds break it. |
| `arrow-names-its-goal` | The quest the arrow names is the quest of the guide's goal at the arrow's step and goal. |
| `arrow-target-visible` | Whenever the arrow leads to a line it took, of any size, the guide window says where: the strip, or the On the way list's first row. |
| `on-the-way-agrees` | The line the arrow holds is never off the route in the On the way list. |
| `way-holds` | A line of the On the way list does not go on the way, off the route and on the way again within 30 s while the player stays within 10 yd and the arrow leads to the same goal. |
| `list-in-walking-order` | The On the way list's rows read in walking order: the held line, the work on the way now, each later leg, then the work off the route. |
| `row-verdict-agrees` | A row of the On the way list says Now only while the arrow holds it. A line on the way says If passing, a line on a later leg says Later, and a line off the route or not weighed says nothing. |
| `arrow-line-is-a-row` | While the On the way list shows rows, the line the arrow holds is its first row. |
| `one-place-per-line` | The Route now strip and the On the way list never both name the line the arrow holds. |
| `arrow-colour-follows-owner` | The arrow's drawn body is pink at every distance while it leads to a line it took, and not pink on a corpse run, a point set by hand or a trip. |
| `work-on-the-way-is-not-off` | An objective line whose nearest camp adds under 20 yd to the walk the arrow leads is never off the route in the On the way list, even when the guide's own next stop is that line and the step reorder owns it. |
| `picked-step-holds` | A step the player looked at with Next or Prev stays on screen while the live step is the same and the player does nothing else (no skip, click, Back, setting, quest event or walk off, and the step is not done). A new zone, which places the guide again, must not undo the look. |
| `on-the-way-areas-are-pink` | The map areas of On the way lines are pink whether or not the arrow is on them. The area of the guide's goal is not pink. The dotted line is pink only while the arrow is on an On the way line. |

`HARDCORE` in `scenario.rs` makes the character Hardcore (`C_GameRules.IsHardcoreActive`), the way the addon reads it. A pending rule (the `pending` option of `SCN.rule`) runs only in a test that names it, so the default set stays green.

## Add a rule

1. Add `SCN.rule("name", "the promise", function(f, h, S) ... end)` to `tests/lua/scenario_rules.lua`. The function returns a message when frame `f` breaks the rule.
2. Add two tests in the `rules` module of `scenario-routes.rs`: one frame list that breaks the rule and one near it that does not.
3. If a field is missing from the frame, add it in `sample` in `tests/lua/scenario.lua`.

Every scenario and every random evening checks the new rule at once.

## Add a scenario

1. Pick a scene. `Scene::way` is Elwynn with a guide of your own (`on_the_way_guide`, `off_the_way_guide`, `camp_guide`). `Scene::cards` is the world of the Next stop card tests: guides `test/far`, `test/fields` and others, open one with `E.SetGuide` in `setup`. `Scene::free` is the same character with an open log for Free mode: `take(7001, 7002)` and `F.Start()` in `setup`, then play with `byQuest = true` so the player does the work of the quest the arrow names. Set `free.pick` to `near`, `xp` or `balanced` first. `Scene::advice` holds quests in the log for the Route advice card: turn on `behavior.routeAdvice`, open `test/near` with `E.SetGuide`, and change the detour of a quest in `DETOUR`.
2. List the events as Lua. Each has `at` seconds and a `kind`: `fight`, `die`, `revive`, `fly`, `wander`, `stand`, `progress`, `finish`, `abandon`, `skip`, `click`, `next`, `prev`, `zone`, `set`, `back`, `party`, `guide` or `call`. `next` and `prev` press the guide window's step arrows; `zone` enters a new zone, which places the guide again. `party` brings in a party member (`name`), puts them on a quest (`on`) and receives their message (`text`). `guide` opens a guide (`id`) by hand. An event with `when = "near-held"` waits until the arrow holds a line and the player is within 15 yards of it.
3. Call `played(guide, setup, "events = ...", seconds)`, or `played_in(&scene, setup, ...)` for another scene. Assert that `broke` is empty and that `stats` shows the play was not empty (a line was held, the strip showed).

## Random evenings

`SCN.fuzz(seed, options)` makes a list of events from a seed. Each kind is a function in `SCN.FUZZ`; a scene adds kinds of its own (Free mode adds `pin`, `unpin`, `leaveout`, `take` and `pick`; the Route advice scene adds `levelup`, `zone`, `later`, `reload`, `take`, `detour`, `progress`, `finish` and `answer`). The same seed gives the same list. A failure prints the seed and the events, so the evening can be played again. To search more seeds, set `SCENARIO_SEEDS` (`300` plays seeds 1 to 300, `301-400` plays that range) and, for longer evenings with more events, `SCENARIO_SCALE` (`3` makes every evening three times as long). Set `SCENARIO_KEEP_GOING=1` to play every seed and list each failing seed with its first fault, in place of stopping at the first. `SCENARIO_BEFORE` and `SCENARIO_AFTER` set the seconds of frames printed around a fault (6 and 2). A fault's events name the player's acts (`pin 7007`, `take 7006`, `leave out 7001`).

## Real data

The scenario world holds made-up quests, so it cannot show a fault of the data. The tests in `realworld.rs` load the whole addon, the shipped guides and the golden Codex slice. The slice is the real Durotar, the Barrens, Orgrimmar, Elwynn Forest and Stormwind, with their quests, NPCs and spawns. The oracle is the data, not the addon: the world slice marks each holiday quest with `event`, and each NPC holds its side and its spawns. Each quest takes the QuestXP table's reward for its level, because the slice records no XP.

For each character of `CHARS`, Next stop's places count no holiday quest, no giver of the other side and no giver without a spawn. Its pick of another place pays 1.5 times staying. It picks another continent only when no place on this one pays two thirds of that. A Hardcore pick has a quest of the player's level or up to 2 above. Add a character to `CHARS` to cover another race start or level.

The evenings play the shipped guides with the arrow player on the same data, through deaths, walks away and level jumps. Each start of `EVENING_CHARS` plays the plain guide, Autopilot and Autopilot on Hardcore. Two starts open a guide the character outgrew. The player presses the Next stop card and the banner's Jump to the guide for the level 3 seconds after each shows, as a player does. Every scenario rule checks each second of the evening, with the scale of the map the player stands on. An evening breaks a rule when one of these happens:

- Next stop picks a quest that the data says the character cannot take.
- Next stop picks a place that pays under the bar.
- A look of Next stop stops at "the guide has work here" in an outgrown guide.
- A scenario rule breaks, the player is stuck, or a rule of the arrow player breaks.
- Autopilot earns under 0.85 times the plain guide's XP a minute in the same evening. The XP of a level jump is left out of both.

A guide can lead past the Codex slice, as the Durotar guide does into Tirisfal Glades. The arrow player pays such a quest by the guide's level for it. The Codex then answers for that quest with the same level and reward, from the open guide or any listed guide. Next stop then sees the work that the player is paid for, in Silverpine Forest too.

`SCENARIO_SEEDS` and `SCENARIO_SCALE` work as in random evenings. `SCENARIO_ONLY=rogue` plays only the starts whose name holds the text.

The test `evenings_with_new_zones_and_step_looks_keep_the_arrow_steady` plays the same starts with a new zone every few minutes and the player's own Next and Prev (`CLICK_KINDS`). The arrow may turn back at most once, and no rule may break. The sim's `zone`, `next` and `prev` events are the ones of the scenario kit: a new zone places the open guide again, and the arrow player starts its count of reversals over after a look, because the look is the player's own change. `SCENARIO_FAMILY=clicks` plays them in `engine_scenarios::campaign` over whole runs.

## Creature lists

A quest line is worked at every creature that counts for it. A kill line may count several (Kodo Roundup: an Aged, a Dying or an Ancient Kodo). An item line may drop from many (Centaur Bounty: every centaur at 20 percent). One list answers for every reader. In the quest database it is `QuestDB.ObjectiveNpcs` and the item's drop sources. A pack built before the credit field has one target per line and the eight best droppers, so the loaded guide adds the creatures its goals name (`Engine.GuideLineNpcs`). In the engine it is `Own.goalNpcs`. In the Codex it is `Codex.KillNpcs`.

| Test | The promise |
|---|---|
| `quests::every_creature_a_kill_line_counts_is_marked_on_nameplates_the_skull_and_the_map_1614` | Each creature of a kill line has a nameplate icon, a skull and a map spot. |
| `quests::every_creature_that_drops_a_quest_item_at_the_best_chance_gets_the_loot_mark_1614` | Past the eight best droppers, every creature within half of the best chance keeps the loot mark. |
| `engine_credit_creatures::*` | The routing report's shared-work line, the work line beside the creatures, the quest marks and the loot marks name and use every creature of the line, also with a pack that has no credit list. |
| `mob_markers::every_creature_a_kill_line_counts_gets_its_spawns_marked_1614` | The map's spawn markers cover every creature of the line. |

`forge data questdb` prints how many quests and lines have a creature list, and how many items have more drop sources than the cap.

## Reports

`node tools/check-report.js report.txt` checks a pasted routing report against the rules that a report can show. The report keeps the last 40 arrow changes, so it can show a flip and a quick walk away. It cannot show where the player stood. Add a fixture to `tests/fixtures/routing-reports/` and a test to `tests/report-rules.test.js` for each new report fault. The fixture `reorder-rested-at-camp.txt` holds the report of a step the reorder rested for six minutes (rule `no-long-reorder-rest`). The fixture `festival-trip-after-back.txt` holds the user's report of 2026-12-02: a trip that let go of the arrow for its own quest and came back 7 s later (rule `no-trip-restart`), then a trip by itself 20 s after a Back (rule `back-holds`). The fixture `collect-line-walk-away-old-build.txt` holds a line let go as a walk away 16 s after the arrow took it (rule `no-quick-walk-away`), from a build before the nearest-edge fix. The fixture `stonetalon-thunder-bluff-owners.txt` holds the user's Thunder Bluff report of 2026-12-02. The arrow that takes lines was refused four times in two seconds while the step reorder held the step (rule `no-refusal-storm`). It let a hand-in go one second after it took it (rule `no-quick-line-release`). The reorder then kept its step out for minutes (rule `no-long-reorder-rest`). The fixture `stv-started-raptors-no-row.txt` holds the user's Stranglethorn report of 2026-12-05: three Lashtail Raptor kills for quest 568, and no report row names the quest (rule `started-work-is-named`). One rule, `Own.hereReach`, lifts the mob level limit for work the player began. The fixture `zeppelin-off-at-orgrimmar-gate.txt` holds the user's report of 2026-12-10: the route stays on the zeppelin while the player stands at Orgrimmar's gate, 242 yd from its tower (rule `ride-ends-when-off`). A ride ends at its landing, or after 5 s off it on dry ground, moving or standing (`Transit.Riding`, `board.check`). A target change on the way keeps the ride (`Travel.KeepRide`). The tests are in `travel.rs` and `nav-transit.rs`. The fixture `scarlet-monastery-closed-tab.txt` holds the user's Undercity report of 2026-12-10. It names a guide and a step as "nil" (rule `report-says-no-nil`). A hand-in row says "a kind it does not take" (rule `row-reason-fits-its-kind`). The loading screen counts as the slowest frame (rule `login-frame-not-the-load`). `GuideLog.GuideName` and `GuideLog.StepName` name every guide and step. An aim poll that weighs no line says why (`aim.weighed`, `aim.why`).

## Not covered yet

- Free mode's sync quest mode.
- The quality of a Free mode order: the rules check that every quest is led to and handed in, not that the order pays the most XP.
- A player who crosses a map. The simulated player stays on one map, so a scenario that needs the arrow in another zone stops there. Free mode's zone hint (`free.hints`) leads to another zone, so the liveness tests of Free mode switch it off.
