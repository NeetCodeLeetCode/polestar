# The On the way list

The On the way list replaces the While you're here panel. A switch on the My features page turns it on or off: "One On the way list for work along the route" (`fork.onTheWayList`). It is on by default. With the switch off, the panel works as before.

## What the list shows

The list holds the nearby lines that the While you're here poll keeps: objectives, hand-ins, pick-ups, vendors, flight paths and gathering spots. The rows read in walking order:

1. The line the arrow holds.
2. The work on the way now, and the lines nothing weighs (a vendor, a flight path, a line of the step on screen).
3. The work on a later leg, one leg after another.
4. The work off the route.

Within a group, the poll's own order stays: nearest first, with its hold. Rows do not jump.

The line under each row says how the route meets it:

| Words | When |
|---|---|
| Right on your way | The work is on the way now and adds less than a second. |
| On your way · +9 s | The work is on the way now and adds 9 seconds. |
| On your way to Marshal McBride · +4 s | The work fits before the guide's stop at Marshal McBride. |
| Later on your way · +4 s | The work fits after the last guide stop that the planner weighs. |
| Off the route · about 40 s there and back | No leg fits the seconds limit. |
| Kill Bear as you meet them | A wide objective with Autopilot on. |

A line with words of its own (a stranded hand-in, a pick-up for a later guide) keeps them.

## One answer for every surface

The arrow's own planner gives each line one answer (`Own.hereWay`, PR 142). It sets `e.way` to "now", "later" or "off", with the seconds the line adds and its leg. The poll weighs the lines also when Take nearby objectives is off, so the list always has an answer. The arrow, the list, the routing report and the scenario kit all read this answer.

## With Autopilot on

- The list shows only the work that the route passes: "now" and "later" lines. A line off the route stays out of the rows. The full list (`Engine.GetWhileHereList(true)`) keeps it for the quest item button and the log.
- A wide objective (`Own.wideGoal`: bears all over a zone) is a row, worked as the player meets it. The quiet line under the step (`Course/Aside.lua`) does not show.
- The close button on the held line's row skips the objective for good on this character (`Engine.SkipHeldLine(true)`). The guide's own step for it stays.
- A click on a row still aims the arrow at its line. Autopilot lets the player go off course on purpose.

## With Autopilot off

- Work off the route shows at the end of the list, dimmed.
- The close button mutes the line near here, as before.

## One place names each line

While the guide window is open, the held line is the list's first row, with a stripe in the detour colour. The Route now strip and the On the way toast leave that line to the row (`UI.WayNames`). The strip still says a line that the list does not hold, such as a Next stop trip. With the window hidden, the toast says the line as before.

## Scenario rules

| Rule | What it checks |
|---|---|
| `on-the-way-agrees` | The line the arrow holds is never off the route in the list. |
| `list-in-walking-order` | The rows read in walking order. |
| `arrow-line-is-a-row` | While the list shows rows, the held line is its first row. |
| `one-place-per-line` | The strip and the list never both name the held line. |
| `arrow-target-visible` | The strip or the list's first row names the held line. |

## Where the code is

- `Core/StopPlanner.lua`: `Plan.leg` and `Plan.legSecs`, each stop's cheapest leg.
- `Core/Engine.lua`: `Own.hereWay`, `Own.wayList`, `Own.wayRank`, `Own.waySub`, `Own.wayHides`, `Engine.ListHoldsArrow`.
- `UI/OnTheWayList.lua`: the panel's name, `UI.WayNames` and the held row's stripe.
- `UI/GuideFrameHere.lua`, `UI/WhileHere.lua`, `Nav/Layers.lua`: one call each into `UI/OnTheWayList.lua`.
