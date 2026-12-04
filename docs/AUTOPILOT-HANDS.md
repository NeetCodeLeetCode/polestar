# Hands off with Autopilot

Hands off is part of Autopilot. It has no switch of its own.

With Autopilot on, the route decides and the screen informs. These prompts stay quiet:

| Prompt | What changes |
|---|---|
| While you're here rows | With the On the way list on, only the work the route passes is listed, in walking order. With the list off, objectives, hand-ins and pick-ups are not listed. Either way, the arrow that takes nearby objectives weighs them and takes the ones worth it. |
| On the way toast | The toast does not show. The list's first row says where the arrow leads, or the Route now strip with the list off. |
| Route advice card | The card does not show. Autopilot never abandons a quest by itself. A Hardcore character keeps the card while its own Route advice setting is on; Autopilot never writes that setting there. |
| Next stop card | The trip starts by itself, with the card's gates (Go on the card). A notice says why, with Back. A Hardcore character keeps the card. |

Sell, repair, rune, flight path and gathering reminders stay as they are. They are not route choices.

## Nearby objectives with Autopilot

The arrow takes a nearby objective only when the planner's worth-it rule passes (`Own.hereAutoAim`, `Plan.Best`).

- The poll keeps room for the hidden route lines (`Own.hereCap`). Every kept line gets its own place on the way (`Plan.Legs`).
- If more lines are kept than the planner searches (`Plan.MAX`, four), the held line and the lines whose own leg pays most go first (`Own.hereRank`). So the planner searches the lines that the route passes, not the four nearest.
- A walk away from a line the arrow took puts off that objective only (`Own.handsRestId`). It rests until the live step changes, never for the zone. On a later leg the arrow takes it again only when the path passes near it.
- On a Hardcore character the arrow takes hand-ins and pick-ups only (`Own.aimOn`, `Own.aimSafe`); kills stay the player's own, as the "Take nearby objectives" setting leaves them. A finished quest is never stranded after a trip.
- Every "on the way" measure of another line (its detour, the walk check, a vendor on the route) is taken against the guide's own stop while the arrow holds a line it took (`Own.hereRoute`, `Own.hereRouteWp`), not against the held line. So the list the held line is weighed through does not change with the arrow's own aim. The held line itself is measured to where the arrow leads.
- A line the arrow took through a path keeps that path's seconds while the seconds limit stays (`Own.autoTookSecs`), so a work line that scored only as the first stop of a hand-in's path is not given up and taken again at every poll.
- A line the arrow took stays when the guide moves to its next step. The held line's scores are measured through the guide's new stops (`Own.autoRestop`). Only a line done, gone, walked away from, skipped or on another continent goes back to the guide.
- The close on the held line's row puts the objective away for good on this character (`Engine.SkipHeldLine(true)`, `CharState().nearbyNever`). With the list off, the Skip on the Route now strip does the same. The guide's own step for it stays.
  With Autopilot off the list is not read, so the hints work as before.
- A Skip returns the arrow to the guide in the same pass (`Engine.SkipHeldLine` evaluates). A pick of the goal the guide already leads to clears the aim (`Engine.AimGoal`), so it holds nothing.
- A dungeon quest row (`Own.hereDungeons`) is taken by the arrow only when `Own.dungeonAnswer` for its dungeon is Run (`Own.hereDungeonHeld`); otherwise it is a row for the player's hand. A pick of the player's own (`aim`, not the arrow's line) ends when the level or zone changes (`Own.aimHoldTick`, `Course.Situation`), like the Back.
- Work the arrow took on the way (a line it holds, or a step the reorder put on screen before the live one) walks its
  spawn spots ahead. A spot the player stood in for 20 seconds with no fight or progress was cleared on the way, so the
  arrow moves on to the nearest spot not cleared nor searched lately (`Own.wayDwell`, `Own.AIM_IDLE`). It never waits
  there for a respawn, and a cleared spot is no longer where the line is measured to. With no such spot left, the line
  is put off until the live step changes, and a reordered step goes back to the guide's order. A guide step done in its
  own order keeps the camp hold: a camp worked in the last five minutes is not left.
- A spread-out kill or collect objective (`Own.wideGoal`: `spread`, real spawn areas, a count of 2 or more) follows the same worth-it rule. If the arrow does not take it, the list shows it as a row: "Kill Bear as you meet them". With the list off, the live step's quiet line names it, for example "Bear Heart: 2/8 · kill Bear as you meet them". It shows on a line of its own under the way to another zone. The line reads the quest log, so the guide's own step later asks only for what is missing. The Course holds the line (`Course/Aside.lua`), and `Own.hereWideTick` is its one writer.

With Autopilot off, the rows, the toast and the rests work as before.

If "Take nearby objectives" is off, nothing takes the lines, so the rows keep showing.

With Autopilot off, every prompt works as before.

## Next stop by itself

`NSC.Auto` in `UI/NextStopCard.lua` runs where the card would show, after every gate of the card: Autopilot on, a level-range guide, the guide's own arrow 300 s or more away, no guide that leads on in this zone, a place that pays 1.5 times the open guide's own zone, not told or answered at this level, not within 10 minutes of another place, and not in combat, dead, in an instance or on a flight.

A switch from a guide the character outgrew opens the guide for the level in the same tab (`NSC.OpenGuide`), as the end
of a guide does. Outgrown guides do not pile up as tabs, and a full row of tabs does not stop the switch. Back puts the
old guide back in that tab. While Autopilot hands over this way (`NSC.HandsOver`), the guide window's outleveled banner
(Jump or Stay) stays quiet. A Hardcore character keeps the banner.

The guide that opens at login (`Engine.StartingGuide`) and the guide that a finished guide hands off to follow the same
rule (`Own.handOff`, `Places.HandOff`). While Autopilot hands over, the guide for the level opens when the guide at hand is
behind the character (`Course.Standing.Behind`: past its top level or outgrown), and the guide has no work left or pays
less than the guide for the level by `Bar.LEAVE`. Next stop ranks by the same yardstick (`NextStop.Entry`).

It does not start over a trip or a point the player has. The Course's "trip" planner makes the move, so another planner that holds the arrow can refuse it. The next look tries again.

The notice stays 20 seconds. Back ends the trip, or opens the guide that the switch left (`NSC.Back`, `Engine.OpenTab`). The answer for the place is kept as with Go: Back is the answer, so the place does not come back at these levels.

## Where the code reads it

- `Core/Hands.lua`: `Hands.On()` and `Hands.HidesLine(kind)`.
- `Engine.GetWhileHereList` leaves out the route lines off the route (the On the way list, `docs/ON-THE-WAY.md`), or every route line with the list off. `Own.handsAt` maps a place in that list to the line's place in the planner's list, so a click or a dismiss on a row means its line.
- `OTW.Due` in `Core/OnTheWay.lua` records "Autopilot decides" as the reason for no toast.
- `RAC.Enabled` in `UI/RouteAdviceCard.lua` returns false.

## Build order

The plan is `autopilot-hands-off-2026-11-30.md` in the research folder. H1 hides the three prompts. H2 and H3 make the Next stop card act on its own, with a Back link.
