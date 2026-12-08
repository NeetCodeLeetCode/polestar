# Local PC to-do list

This list holds work that needs a Windows PC with the game data, the Forge build or the game itself. A cloud session cannot do it.

Run one task at a time. Tasks are ranked by value, highest first.

## How to use this list

1. Do the one-time setup below, once per PC.
2. Pick a task. Run "Start a task" with the task's branch name.
3. Paste the rules block into the coding agent first.
4. Paste the task prompt second.
5. When the agent finishes, run "Finish a task".

Terms used here:

- `forge` is Polestar Forge, the Rust tool that builds the data and the routes.
- `data/forever` is the built game data. Engine tests read it. The cloud cannot build it.
- A scenario rule is a check in `tests/lua/scenario_rules.lua` that runs on every second of a simulated evening.

## One-time setup

Skip a step when the tool is already installed. Use a normal PowerShell window, not an admin one.

1. `winget install --id Git.Git -e`
2. `winget install --id OpenJS.NodeJS -e`
3. `winget install --id Rustlang.Rustup -e`
4. `winget install --id GitHub.cli -e`
5. `gh auth login`
6. `irm get.scoop.sh | iex`
7. `scoop bucket add versions`
8. `scoop install versions/lua51`
9. `git clone https://github.com/NeetCodeLeetCode/polestar.git`
10. `cd hophopquest`
11. `git switch next`
12. `git config user.email`
13. `cd rust`
14. `cargo build --release`
15. `cd ..`
16. `$env:LUA = "lua51"`
17. `.\rust\target\release\forge.exe data build`
18. `.\rust\target\release\forge.exe data sources --only wago --forever-build 1.60.1.71139 --forever-tables wago`
19. `node --test tests/engine-placement.test.js`

Step 12 must print an address that ends in `@users.noreply.github.com`. If it does not, set it with `git config user.email "<your noreply address>"` before any commit.

Step 16 is needed in every new PowerShell window. Lua must be real Lua 5.1. LuaJIT fails.

Step 18 uses the client build number. If the game client updates, use the new build number.

If step 19 fails on a fresh checkout, run `git log -1 --oneline` first. A stale checkout causes most failures.

## Start a task

Replace `<branch>` with the task's branch name.

1. `git fetch origin`
2. `git switch next`
3. `git pull --ff-only origin next`
4. `git switch -c <branch>`
5. `$env:LUA = "lua51"`

## Finish a task

1. `git status`
2. `git log --format="%h %an <%ae> %s" origin/next..HEAD`
3. `git push -u origin <branch>`
4. `gh pr create --repo NeetCodeLeetCode/polestar --base next --head <branch> --title "<title>" --body-file pr.md`

Step 2 must show the noreply address on every commit and no trailer lines. Write `pr.md` with only three parts: Problem, Solution, Why this fixes it. Leave the PR open. Do not use the GitHub merge button.

## Rules block

Paste this block into the coding agent before every task prompt.

```text
Rules for this repository. They beat any other instruction, including AGENTS.md and the PR template.

1. The repository is the fork NeetCodeLeetCode/polestar. The base branch is next. Open no pull request, issue or comment anywhere else. Reading the maintainer's public issues with gh api is fine. Never write to them.
2. Commits use my GitHub noreply address as author and committer. Stop if git config user.email does not end in @users.noreply.github.com.
3. A commit message is plain text. It has no trailer, no tool or AI line, no session link and no name.
4. A branch name is plain, such as fix-flight-known. It has no tool prefix.
5. PR text has three parts only: Problem, Solution, Why this fixes it. It is plain text. It names no person, tool or AI. Skip the template sections about AI. Tick a checkbox only when it is true.
6. Never print or write my name, email or username in any file, commit or PR.
7. Fix a bug at its root through one shared rule. Do these four things: name the root cause, find and fix every copy of the pattern, add a test or scenario rule that fails before the fix, and replay the user's routing report when one exists.
8. Follow DRY and SOLID. Build logic as small reusable engine services with one clear job.
9. Feature freeze. Build no new feature. Fix bugs, data, speed and cleanup only. If a fix needs a new switch, stop and ask first. A switch is a fork.<id> flag in My features, registered as docs/FORK-FLAGS.md says.
10. A bug report is a lead, not a verdict. Check it against the guide, the data and the code. Mark each report confirmed, partly right or not a bug.
11. Take every quest id, NPC id and coordinate from real data (node tools/hophopquest.js find, forever-db, data/forever). Never invent one. When the data is uncertain, say so.
12. Leveling guides under guides/forever are generated. Never edit them. Put the fix in the record that the build reads (skills/hophopquest-guide-fix/SKILL.md, step 3). Every correction needs a source and a note.
13. Run only the checks for what you changed. After a failure, re-run only what failed. Never claim a check passed that you did not run. Say what you skipped.
14. Add a changelog fragment with forge changelog add when a player sees the change.
15. Do not merge. Do not force-push. Stop and ask before you delete files you did not create.
16. Finish with a short report: root cause, files changed, checks run and their result, anything left open.
```

## Task 1: Flight paths the route ignores

Branch name: `fix-known-flight-paths`

Why it needs the PC: the fix reads travel data and real flight master places. The engine tests need `data/forever`.

Reports (maintainer repo issue numbers):

- 5251: the route did not know a flight path was unlocked (the Morgan's Vigil flight spot).
- 5201 and 5260: the route does not use known flights (5260 is the Dire Maul guide).
- 4546: no flight suggested in the Mount Hyjal guide.
- 4295: no flight suggested after quests were done out of order (Sunken Temple).
- 4694: the guide sent the player to Darkshore on the way back to Mount Hyjal.

Open upstream pull request 5160 covers one variant. Read it first with `gh api repos/fitzforge/polestar/pulls/5160`. Do not duplicate it.

Prompt:

```text
Task: find why the route ignores flight paths the player already knows.
Reports: maintainer issues 5251, 5201, 5260, 4546, 4295 and 4694. Read each with gh api repos/fitzforge/polestar/issues/<n> (read only). Read open pull request 5160 first and say which variant it covers.
Steps:
1. Find the code that decides known flight paths: addon/HopHopQuest/Nav/Travel.lua and where it reads the taxi nodes. Check how the saved list of known nodes is filled and when it is stale.
2. Reproduce each report in a test. Use the Rust addon harness (rust/crates/forge-addontest) or tests/engine-*.test.js. The test must fail before the fix.
3. Name one root cause per pattern. Find every other place that uses the same pattern, including the other faction.
4. Fix it through one shared rule in the travel code.
5. Add a scenario rule or a case in docs/SCENARIOS.md style. Replay any routing report that matches.
6. Run: node --test tests/engine-placement.test.js and the Rust test you added.
Done when: each report has a test that failed before and passes now, or a written reason it is a different bug. Open one PR to next.
```

Done when:

- Each of the six reports has a test or a written reason.
- `node --test tests/engine-placement.test.js` passes.
- The fork CI run for the PR is green. Count the real check runs, not only the failures.

## Task 2: Wrong steps in leveling guides

Branch names: `fix-guide-sunken-temple`, `fix-guide-mount-hyjal`, `fix-guide-riverglades`, `fix-guide-feralas`, `fix-guide-xylem`, `fix-guide-videre-elixir`

Why it needs the PC: a guide fix changes a data record. `forge data check-corrections` and the guide checks need `data/forever`.

Run one guide per branch and per PR. The counts below come from the reports found so far. The agent must search for more.

| Guide | Reports found | Note |
|---|---|---|
| Sunken Temple | 5345, 5252, 5222, 5215, 5214, 4295 | 7 reports in total. Pre-quest and quest order. |
| Mount Hyjal | 5303, 5209, 5204, 4829, 4695, 3929, 3487, 4546 | 6 or more. Includes a Z-axis (height) problem and a quest that needs gathering, not killing. |
| Riverglades | 5325, 5188, 5030 | 6 reports in total. 5030 is an underground NPC place. 5188 is a flight master place. |
| Feralas | 5283, 5255, 5249, 4524, 4400 | 6 reports in total. 5255 is a hand-in lag report (see Task 3). |
| Archmage Xylem | 5152, 4996 | 4 reports in total. Send the player to Sanath Lim-yo at 28,50 first. Check the place against the data before you write it. |
| Videre Elixir (Winterspring) | 5328, 5142 | The guide skips The Videre Elixir and sends the player on without it. |

Prompt (fill in GUIDE and the issue list from the table):

```text
Task: fix the confirmed wrong steps in the GUIDE leveling guide.
Read skills/hophopquest-guide-fix/SKILL.md and skills/hophopquest-triage/SKILL.md first.
Reports: <the issue numbers from the table>. Also search for more:
gh api -X GET search/issues -f q='repo:fitzforge/polestar is:issue is:open label:"guide:<guide label>"'
Skip an issue that has the has-pr label or an open pull request. Say which ones you skipped.
Steps:
1. Triage each report. Mark it confirmed, partly right or not a bug, with the evidence (guide step, quest id, data).
2. Name the pattern of each confirmed bug in one line. Sweep every guide, both factions, for the same pattern.
3. Put each fix in the record the generated guide reads (forever-db/corrections, data/route-fixes.json, data/guide-fixes.json, data/places.json). Add a source and a note.
4. Add a case for each fix in tests/guides-reported.test.js.
5. Run forge data check-corrections, forge guide lint, and node --test tests/guides-reported.test.js.
Done when: every confirmed report has a record fix and a test, and the PR text lists the confirmed, partly right and not-a-bug reports.
```

Done when:

- Every report in the table has a verdict.
- `forge data check-corrections` ends without an error.
- The fork CI run for the PR is green.

## Task 3: Lag spikes on pick-up and hand-in

Branch name: `fix-handin-lag`

Why it needs the PC: only the game can show which handler stalls. The built-in perf probe runs in the game and writes a report to copy.

Reports: 5255, 5237, 5265 and 5326. One more item belongs here: the While-here poll spike of about 245 ms. One cause is fixed: a hub of hand-ins planned up to nine routes in one poll, and now one candidate plans per poll (`Own.hereRouteDue`, test `perf-here-poll.rs`). Check the report again after the fix; a spike that remains is not that.

Do this task after the next upstream sync. The maintainer fixed some of these in newer builds. Check the build first.

In-game steps:

1. Type `/hophopquest perf on`.
2. Play as usual. Pick up and hand in at least five quests. Include a quest with a reward choice.
3. Type `/hophopquest perf report`.
4. Copy the text into a file called `perf-report.txt`.
5. Type `/hophopquest perf off`.

Prompt:

```text
Task: find what makes the game stall when the player picks up or hands in a quest.
Reports: maintainer issues 5255, 5237, 5265 and 5326 (read only). The file perf-report.txt holds a perf probe report from my game. Read addon/HopHopQuest/Core/Perf.lua first to learn the report format.
Steps:
1. Read the spikes in perf-report.txt. List the handler, event and time of every spike over 50 ms.
2. Find the code behind each spike. One known spike: the While-here poll, about 245 ms. Find why it takes that long and what runs on the quest events.
3. Check if the same slow pattern appears in other handlers on the same event. Fix the pattern, not one call.
4. Prove the fix with a test. Use the instruction clock (stub.profile.start with instructions = true, see docs/SIM-TIME.md and the perf tests) or a Rust addon test. The test must fail before the fix.
5. Do not change what the player sees.
Done when: each spike over 50 ms has a cause and either a fix with a test or a written reason it is outside HopHopQuest.
```

Done when:

- The agent names the cause of each spike over 50 ms.
- A second `/hophopquest perf report` after the fix shows no handler of HopHopQuest over 50 ms on pick-up and hand-in.
- The fork CI run is green.

## Task 4: Bugs that need a game check

Branch names: one per bug, such as `fix-gnome-start-zone`.

Why it needs the PC: the agent needs facts from the running game that no data file holds.

| Report | What to check in the game | What to give the agent |
|---|---|---|
| 5340 | A level 13 gnome mage is sent to Zephras Isle (a Skyborne start guide). Open the guide in a new gnome character. Note how you opened it. | The way you opened the guide, and the guide name in the window. |
| 5275 | Right-click an innkeeper. Check if the menus skip and the sell-junk prompt appears. | The setting names that are on, and the steps. |
| 5273 | Try the hearth shortcut in the guide window. Check if it fails. | The steps, and whether the hearthstone is on cooldown or not in the bags. |
| 4993 | Log in for the first time with the dungeon pick-up guide. Check for a wrong accept step until `/reload`. | A routing report: type `/hophopquest report`, copy the text. |
| 5237 | See Task 3. | See Task 3. |
| 5241 | In Hillsbrad, check for human skulls (quest 546) on the map for the kill quests 529 and 567. | A screenshot, and a routing report. |
| 5341 | Turn auto turn-in off and Take the best reward (`qol.rewardAutoPick`) off. Hand in a quest in the Barrens. The report had Take the best reward on, and that setting finishes the turn-in when the reward panel opens (`QoL/Rewards.lua`, `mayTake`). Check that first. | The switch states, and a routing report. |
| 5291 | Play the Tirisfal Glades undead guide as a level 8 mage. Learn the class spells at the Brill trainer. Check if the step "kill these as you meet them" shows as skipped and the guide jumps to the Doom Weed hand-in. | The routing report before and after training, the quests in your log, and whether Skip grey quests is on. |
| 5272 | Open the quest giver picker or the mob picker in Westfall. Check for the "blocked from an action" error. | The full error text from BugSack or the chat frame, and the list of other addons. Do not refactor the popup code: that is the frozen taint work, so stop and ask. |

Prompt (fill in the report row):

```text
Task: fix maintainer issue <number> (read only: gh api repos/fitzforge/polestar/issues/<number>).
My game check: <paste the notes and the routing report here>.
Steps:
1. Find the code path from the player's steps. Name the root cause.
2. Reproduce it in a test that fails before the fix (Rust addon harness or a Node engine test).
3. Replay the routing report with tools/replay-fixtures.js style when the report has a Finished quests line.
4. Fix it through one shared rule. Sweep the same pattern elsewhere.
5. For 5241 also check the guide order with forge data and the quest 529 and 567 kill lines.
6. For 5291 find which rule marks the step skipped: the grey quest skip, the pass of soft goals in the Engine placement, or a saved skip. Check that a step is never skipped while its quest hand-in stays on the route with the quest still open.
Done when: the test passes, the report replays clean and the PR text names the root cause.
```

Done when:

- Each row has a root cause or a written reason it is not a bug.
- Each fix has a test that failed before.
- The fork CI run is green.

## Task 5: Data checks and counts

Branch name: `data-checks-credited-creatures`

Why it needs the PC: `forge data questdb` and the Node engine tests read `data/forever`.

What to do:

1. Run all Node tests that read `data/forever` on the current `next`. Report each failure.
2. Count the quests and items that the multi-creature objective scan changes (fork PR 251). The public-data estimate was 152 items and 387 quests with more than 8 tied droppers. Give the real counts.
3. Count how many item drop map spots the Codex cap of 10 cuts. List the 20 worst items. Do not widen the cap. A wider cap needs a clear yes.

Commands (after setup):

1. `$env:LUA = "lua51"`
2. `$files = (node tools/ci-data-tests.js "tests/**/*.test.js") -split " "`
3. `node --test $files`
4. `.\rust\target\release\forge.exe data questdb`

Step 2 lists the test files that read `data/forever`. Step 4 writes `addon/HopHopQuest_QuestDB`, which git ignores.

Prompt:

```text
Task: measure, do not change behavior.
1. Run every Node test that reads data/forever. List each failure with its first error line.
2. Build the quest data with forge data questdb. Count the kill lines with a creature credit list and the items with more than 8 droppers. Compare with the counts in fork PR 251.
3. Count the items whose Codex drop sources exceed the cap of 10. List the 20 worst by lost drop chance.
4. Write the result to docs/ or a file I name. Change no behavior.
Done when: the counts and failures are in one short report.
```

Done when the report lists the failures, the two counts and the 20 items.

## Task 6: Simulation leftovers

Branch name: `sim-leftovers`

Why it needs the PC: the simulations use real quest data from `data/forever`.

Two open items:

- The Next stop bar (`LEAVE_MARGIN`) gave identical times at 1.0, 1.2, 1.5 and 2.0 on four returning starts. Either the bar is never reached or the patch does not reach it. The simulation cannot tell which.
- The level 34 gnome warlock replay keeps 54 seconds of time that nothing explains.

Prompt:

```text
Task: explain two simulation results. Change no routing behavior.
1. Next stop bar. Read docs/NEXT-STOP.md and docs/SIMULATION.md. Find out if the simulation reaches the bar check on a returning start. Add a counter or log that shows how often the check runs and what share it sees. Run it on the four returning starts.
2. The level 34 gnome warlock replay. Find where the extra 54 seconds come from. Use tools/replay-fixtures.js and the saved report.
Done when: each item has a cause with numbers, and any fix has a test that failed before.
```

Done when each item has a written cause with numbers.

## Task 7: Remaining guide data reports

Branch names: one per group, such as `fix-guide-data-npc-places`.

Why it needs the PC: the same reason as Task 2.

Groups from the triage of the maintainer's open issues:

- Already-known buys (fishing and professions): 5183, 5144, 5149. The maintainer fixed the same pattern in pull requests 5005 and 4908. Wait for the next upstream sync, then re-check.
- Missing or wrong NPC: 5267, 3414, 4685, 5059, 4318, 5030, 4996, 4950.
- NPC offered to the wrong side: 5284. The Repair list in Nearby services offers Argent Quartermaster Hasana to Alliance players in Tirisfal Glades. The Alliance cannot use her, and a high level guard stands next to her. The filter code (`friendly` in `addon/HopHopQuest/Nav/Nearby.lua`) works. Check the faction of the NPC in the Codex data and in `forever-db/corrections/npcs.json`. Then find every other NPC with the same pattern.
- Route and pathing: 4851, 4564, 4524, 4429, 4261, 4170, 4844, 3560, 5154.
- Text: 4712, 5212, 5306, 5218. Upstream pull request 5023 covers 5218, so check after the sync.

- Reports of 2026-12-05 (Task 2 prompt each, one branch per guide): Cooking 1-300 has no step to train Artisan at 225 (5351). Tailoring 1-300 jumps from 225 to 280 (5354). Blacksmithing step 25, Azurelode Mine, Alliance cannot mine there (5366). Leatherworking step 50 misses Cured Heavy Hide (5367). Eva Sarkhoff named as Lucien Sarkhoff (5384). Shen'dralar guide misses the east pylon (5387). Skyborne Zephras Isle step "kill Resaan Nimbuswalker" is an interact (5405). Dire Maul and Legend of Korrak givers that do not offer the quest (5378, 5379, 5369). Enraged Thunder Lizards, Jorn Skyseer, Skyborne Horde (5402): check the race mask first, see the Skyborne note in project memory. Pathing: Dun Algaz tunnel (5399), swim instead of boat in the Sunken Temple guide (5400), mound in Stranglethorn (5372), Scarlet Monastery straight line (5388).

Use the Task 2 prompt for each group. Replace the guide name with the group name.

Done when each issue in the group has a verdict and each confirmed one has a record fix and a test.

## Task 8: Visual reports

Branch names: one per report, such as `fix-lanterns-corners`.

Why it needs the PC: only the game shows the picture. The cloud cannot judge how a window or an arrow looks on a real screen.

Reports (maintainer repo issue numbers):

- 5224: the top left and top right corners of the guide window overflow in the Lanterns look.
- 5223: the 3D guide arrow is not sharp at 1440p.
- 3064: the arrow in the WoW Forever look has a low resolution. The 3D versions look slightly low resolution too.
- 3007: the guide window ignores its maximum height with Grow upward. Fork PR 236 changed the height code, so check on the current `next` first.

Take a screenshot of each report in the game before you start. Use the same look, scale and resolution as in the report.

Prompt:

```text
Task: fix the visual maintainer issue <number> (read only: gh api repos/fitzforge/polestar/issues/<number>).
My screenshot of the problem is in <path>. My look, UI scale and screen size: <fill in>.
Steps:
1. Check on the current next if the problem is still there. If it is gone, say so and stop.
2. Find the code that draws it. For a window corner read addon/HopHopQuest/Theme and addon/HopHopQuest/UI/GuideFrameLayout.lua. For an arrow read the arrow textures and the code that sizes them.
3. Name the root cause. Find every other look or place with the same pattern.
4. Fix it through one shared rule. Tell me where to take a before and after screenshot in the game.
5. Add a test when the cause is logic, such as a size or an anchor.
Done when: the screenshots show the fix in every look that had the problem.
```

Done when:

- Each report has a verdict and a before and after screenshot.
- The fork CI run is green.


## Task 9: Hand-in guide order with class teleports

Branch name: `fix-handin-order-teleports`.

Why it needs the PC: the replay needs the built travel data (`travel.json`). The cloud cannot build it. The change is a routing change, so it needs measured proof.

Report: maintainer issue 5429. A Night Elf Druid in Gadgetzan opens "Hand in your finished quests". Step 1 is a hand-in in Teldrassil, 16,500 yards away. Steps 3 and 4 are hand-ins back in Gadgetzan, about 900 yards away. The player has to teleport out and come back.

Likely cause: `Route.Refine` in `addon/HopHopQuest_FreeMode/Route.lua` prices each stop to stop leg with `Nav.EstimateTravelCooperative`. That call does not pass the `later` flag of `Nav.EstimateTravel`. So only the first leg, from the player, may use Teleport: Moonglade. Every later leg is priced by flight. Starting in Teldrassil then looks cheaper than finishing the local hand-ins first. The comment in the file says only legs from the player may spend a Hearthstone or teleport. That is right for the Hearthstone, which has a long cooldown. It is wrong for a class teleport with no cooldown.

Prompt:

```text
Task: fix the hand-in order of maintainer issue 5429 (read only: gh api repos/fitzforge/polestar/issues/5429).
Steps:
1. Replay the report's quest log (quests 2874, 2876, 3022, 351 done, the player in Gadgetzan, Teleport: Moonglade known) and print the order and cost of each leg.
2. Confirm the cause above. If it is wrong, name the true cause with numbers.
3. Let legs after the first price class teleports that have no cooldown (an entry of Transit.Teleports whose `length` is nil or 0). `Nav.EstimateTravel` already has a `later` flag that Dungeons/Handin.lua uses for this: start from it. Keep the Hearthstone and any teleport with a cooldown on the first leg only, so one tour never spends it twice. Put the rule in Nav.EstimateTravel, not in Route.lua.
4. Show the total tour time before and after for the report and for 20 other starts (other classes, other cities). Show that no tour gets longer.
5. Add a test that fails before the change.
Done when: the report's order puts the Gadgetzan hand-ins first, and the numbers show no loss on the other starts.
```

Done when:

- The order, the cause and the before and after times are written in the pull request.
- The fork CI run is green.
