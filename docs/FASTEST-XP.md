# Autopilot (Fastest XP)

Autopilot, named Fastest XP before, is one switch, `behavior.fastestXp`, that sets the leveling settings to their fastest values.
The code is `addon/HopHopQuest/Core/FastestXP.lua`. The keys and file names keep the old name.
The command is `/hophopquest autopilot`; `/hophopquest fast` is the same command. The engine does not know the mode exists.

## What it does

- If you turn it on, it saves the value of each lever setting, then writes the lever's value with `ns.Set`.
- The Options rows show the values in use. The engine reads the same keys as before.
- If you change a lever setting by hand, the mode stays on and the state reads "customized".
- If you turn it off, it puts back the saved value of each setting that still holds the mode's value.
  A setting you changed by hand stays as you set it.
- The saved values are in `fastest.undo` in the profile. A profile string never carries them.

## The levers

`FX.LEVERS` lists them: key, value, group and label.
A lever with `hardcore = "leave"` is not written on a Hardcore character.
A key that no module registers is passed over.
`tests/fastest-xp.test.js` names a lever whose key no module registers.

## Best settings

The My features page has a Best settings row in "Routing and arrow", behind the switch `fork.bestSettings`.
If Autopilot is off, the row turns it on, which writes every lever. If Autopilot is on, the row writes every lever again
over a change you made by hand. Both ways are the commands `/hophopquest autopilot on` and `restore` (`FX.Best`).

`FX.LEVERS` is the one table of the best-time mix. Change a value there and nowhere else.
The mix leaves `fork.liveOrder`, the order by XP (`behavior.stepReorderXp`) and Route advice (`behavior.routeAdvice`) off.
It turns on the next stop, the On the way list, shared kills, the toast, the worth-it rows and the land speed.
The sims of 2026-12-03 and 12-04 (8 level 1 starts; calm to level 60, seed 1; calm and life families to level 30, seeds 1 to 3) set this:
- Autopilot is 3.8% faster than the plain guide at level 60. About 86% of that is quest work the skip settings leave out.
- The live order gains 0.11% and the order by XP 0.09% at level 30. Both are under the 0.5% bar for a lever.
- Route advice cannot be measured in the sim. It is a card, so Autopilot keeps it off. It stays in My features.
- The step reorder (`behavior.stepReorder`) gains no time over 30 levels, but it stays on. While it is on, the arrow planner
  leaves the guide's own next stops to the guide's order (`Plan.ownFirst`). Without that, the first hour of a new Durotar
  character is about 10% slower (XP a minute, 6 of 6 runs), and six scenario tests fail: the bears on the way, a calm
  run, the radius, the camp evening, real-data evenings and the speed budget.
To turn a lever back on or off, change its value in `FX.LEVERS` with new sim proof and those tests.
The order by XP works only while the step reorder or the live order is on.

`behavior.routeAdvice` is a lever with the value off: Autopilot turns the cards of docs/ROUTE-ADVICE.md off.

Autopilot asks fewer questions: the route decides and the screen informs.
The While you're here rows of objectives, hand-ins and pick-ups, the On the way toast and the Route advice card stay quiet.
The Next stop trip starts by itself, with a notice and a Back button. See docs/AUTOPILOT-HANDS.md.
With Autopilot off, the hints work as before.

`behavior.deathskips` is a lever with the value off. The fastest route walks and does not die on purpose.
If you turn deathskips on by hand, the state reads "customized".

The mode never writes these settings: group quests, dungeons, gathering spots, missable warnings,
the guide end, the zone choice, class teleports and the Shortest Path Forever hand-off.

## Where it shows

- Options, Guide, Automation, section "Fastest XP", and first among the Guide Essentials.
- Quick settings, first row.
- `/hophopquest fast` (state), `/hophopquest fast on`, `off` and `restore`.
- If you turn it on, chat says one line with the number of settings it changed. `/hophopquest autopilot` lists every setting it writes.
- The help text is one string, `FX.HELP`, that Quick settings and the Options row both show.

## Safety that does not depend on this file

- Class quests and chains are never skipped (Skip slow quests, Own.slowSkipped).
- A quest in the log stays.
- Deathskips stop at level 10 and never run on Hardcore (Own.deathskips).
- Nearby lines offer only mobs a few levels over the player (HERE_MOBS_ABOVE).

## What the speed test shows

`rust/crates/forge-addontest/tests/addontest/engine-live-ablation.rs` measures the mode in the simulated walk of
`engine-live-speed.rs`: six kill quests in one zone, a player that follows only the arrow at 7 yards a second.
The measure is yards walked until the last quest is done. It is not a measure of XP an hour in the game.

Result, 9 scenarios for each row (zones 1 to 3 and zones 4 to 6), with the mode at its levers after PR 35 (order by XP):

| Arm | Random guide order | Guide that walks nearest first |
|---|---|---|
| Fastest XP against the defaults | 36 to 38 percent fewer yards | 17 to 19 percent fewer yards |
| Mode without the step reorder | 20 to 31 percent fewer yards (the reorder gives the most) | 9 to 10 percent fewer yards |
| Mode without nearby objectives (aim) | 0 to 3 percent fewer yards than the mode | 1 to 5 percent fewer yards than the mode |
| Mode without order by XP | no change | no change |

- With the step reorder on, the arrow's own pick of nearby objectives can walk up to 5 percent more in this walk.
  Each quest here is a step the reorder already sees. The walk has no hand-ins or later-step objectives, which is what aim is for.
  Aim stays in the mode until the in-game test shows it costs time. The test holds it at 5 percent at most.
- Order by XP changes when the XP arrives, not the yards, so this walk cannot show its gain. It never takes longer in all than the guide's order (PR 35).
- Skips, automation, travel and deathskips cannot change a yard in this walk. The table lists them as "not measured here".
- The plates group (quest data, nameplate icons, their loud look and the enemy plate range) shows quest mobs on screen and walks nothing. It is in Best settings so the skulls are on, and no sim measures it. The marker's look (shape, colour, frame, glow, pulse) is no lever: Autopilot never resets it, and the Best settings click puts it at the defaults once.
- The detour budget (5 to 60 seconds) changes nothing with the reorder on. The radius at 180 yards walks at most 3 percent more than the best of 60 to 400.
- Not measured yet: Forge hours to level 60 and the alternate-level test in the game.

## Off-course play

Autopilot does not fight a player who leaves the route on purpose.
If the open guide is Free mode, the follow-up pick-up (`Core/FollowUps.lua`) takes nothing, and the mode's
arrow and step order stay off (`Own.fastOut`).
If you walk away from the guide's step, Course rests its claims as before.
