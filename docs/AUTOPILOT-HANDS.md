# Hands off with Autopilot

Switch: `fork.autopilotHands` (My features, Routing and arrow). Off by default.

With Autopilot on, the route decides and the screen informs. If the switch is on and Autopilot is on, these prompts stay quiet:

| Prompt | What changes |
|---|---|
| While you're here rows | Objectives, hand-ins and pick-ups are not listed. The arrow that takes nearby objectives weighs them and takes the ones worth it. |
| On the way toast | The toast does not show. The Route now strip still says where the arrow leads. |
| Route advice card | The card does not show. Autopilot never abandons a quest by itself. |

Sell, repair, rune, flight path and gathering reminders stay as they are. They are not route choices.

If "Take nearby objectives" is off, nothing takes the lines, so the rows keep showing.

With Autopilot off, or the switch off, every prompt works as before.

## Where the code reads it

- `Core/Hands.lua`: `Hands.On()` and `Hands.HidesLine(kind)`.
- `Engine.GetWhileHereList` leaves the route lines out. `Own.handsAt` maps a place in that list to the line's place in the planner's list, so a click or a dismiss on a row means its line.
- `OTW.Due` in `Core/OnTheWay.lua` records "Autopilot decides" as the reason for no toast.
- `RAC.Enabled` in `UI/RouteAdviceCard.lua` returns false.

## Build order

The plan is `autopilot-hands-off-2026-11-30.md` in the research folder. H1 (this change) hides the three prompts. H2 and H3 make the Next stop card act on its own, with a Back link. H5 turns the switch on after the aim bar and the bench show no mode slower than 1 percent.
