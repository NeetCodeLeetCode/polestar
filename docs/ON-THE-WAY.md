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

## What to do with a row

The line under each row starts with a word that says what to do with the row. The compact window keeps this line. One function reads the planner's answer: `WayVerdict.Of` (`Core/WayVerdict.lua`). It adds no new number.

| Line | When | The row's tooltip adds |
|---|---|---|
| Now · then -> Vrang Wildgore | The arrow leads to the row, taken by itself or by a click. The line names the guide's own goal it goes on to (`Engine.WayNext`). With no goal to name it says "the arrow leads here". | Finish it before you move on. |
| If passing · +120 s | The work is near the path, but the planner does not stop for it. A wide objective says it too. | Do it only if you walk past it, then keep going to the goal. |
| Later · on the way to Marshal McBride · +8 s | The work fits on a later leg, before that guide stop. | Leave it for now. |
| (the old words) | The row is off the route (dimmed), has words of its own, or the planner did not weigh it. | |

The seconds are the ones the planner counted, walking and work together. The tooltip ends with them ("About 120 s."). Its next line says that the guide's later step does the work too, and that the step is shorter or skipped when the work is done on the way. Now wears the On the way colour. The heading names no goal while the arrow is on a row, because the Now line already says where the arrow goes next. The heading names the goal when the arrow is on the goal itself. The other words are muted. A word at the row's right end made the quest name wrap, so the word starts the line under the row instead. The words ride on the `fork.onTheWayList` switch. The routing report names the word of each row ("the row says ..."), and the scenario rule `row-verdict-agrees` checks it.

## The note under the arrow

A muted line under the arrow's time says what to do with the work around it. It reads the same rule as the rows (`WayVerdict.Key`, `WayVerdict.ArrowNote` in `Core/WayVerdict.lua`). It adds no new number.

| Note | When |
|---|---|
| Clear it now | The arrow leads to an On the way line, taken by itself or by a click. |
| Only if passing | The arrow leads to the guide's goal, and the list holds at least one "If passing" row (`Engine.PassCount`). |
| (no note) | A corpse run, a point set by hand, a flight, or the guide's goal with no such row. |

The words differ from the rows on purpose. "Here" is wrong while the arrow is far from the work, and a command ("Kill as you pass") reads badly for work the player may skip. The note shows in travel mode only. It asks the rule four times a second and lays out again only when its words, or the time line above it, change. It rides on the `fork.onTheWayList` switch.

## One answer for every surface

The arrow's own planner gives each line one answer (`Own.hereWay`, PR 142). It sets `e.way` to "now", "later" or "off", with the seconds the line adds and its leg. The poll weighs the lines also when Take nearby objectives is off, so the list always has an answer. The arrow, the list, the routing report and the scenario kit all read this answer.

A line that is one of the guide's own next stops belongs to the step reorder while it is on, so the arrow never starts a path with it (`Plan.ownFirst`). The planner still measures its own leg (`Plan.Best`), so the list and the maps place it on the way as any other line. The arrow's own take does not change. The routing report names the owner ("the guide's own next stop, which the step reorder owns") in place of a limit that was not reached.

## With Autopilot on

- The list shows only the work that the route passes: "now" and "later" lines. A line off the route stays out of the rows. The full list (`Engine.GetWhileHereList(true)`) keeps it for the quest item button and the log.
- A wide objective (`Own.wideGoal`: bears all over a zone) is a row, worked as the player meets it. The quiet line under the step (`Course/Aside.lua`) does not show.
- The close button on the held line's row skips the objective for good on this character (`Engine.SkipHeldLine(true)`). The guide's own step for it stays.
- A click on a row still aims the arrow at its line. Autopilot lets the player go off course on purpose.

## With Autopilot off

- Work off the route shows at the end of the list, dimmed.
- The close button mutes the line near here, as before.

## One place names each line

While the guide window is open, the held line is the list's first row, with a stripe in the detour colour. The Route now strip and the On the way toast leave that line to the row (`UI.WayNames`). The strip says only lines the arrow took (`Engine.HeldLine`); it never names a Next stop trip. With the window hidden, the toast says the line as before.

## Scenario rules

| Rule | What it checks |
|---|---|
| `on-the-way-agrees` | The line the arrow holds is never off the route in the list. |
| `work-on-the-way-is-not-off` | Work whose nearest camp adds under 20 yd to the walk is never off the route, whoever owns the guide's stop for it. |
| `list-in-walking-order` | The rows read in walking order. |
| `arrow-line-is-a-row` | While the list shows rows, the held line is its first row. |
| `one-place-per-line` | The strip and the list never both name the held line. |
| `arrow-target-visible` | The strip or the list's first row names the held line. |

## Where the code is

- `Core/StopPlanner.lua`: `Plan.leg` and `Plan.legSecs`, each stop's cheapest leg.
- `Core/Engine.lua`: `Own.hereWay`, `Own.wayList`, `Own.wayRank`, `Own.waySub`, `Own.wayHides`, `Engine.ListHoldsArrow`.
- `Core/WayVerdict.lua`: `WayVerdict.Of`, the word of a row.
- `UI/OnTheWayList.lua`: the panel's name, `UI.WayNames`, the held row's stripe, `UI.WayVerdict` and `UI.WayLine`.
- `UI/GuideFrameHere.lua`, `UI/WhileHere.lua`, `Nav/Layers.lua`: one call each into `UI/OnTheWayList.lua`.

## Look and motion

With the switch on, the panel has a bright bar on its left edge, a soft accent glow behind its rows and a fading rule under its header (`UI/OnTheWayFx.lua`). The bar and the glow breathe slowly while the list shows.

- A row that comes new gets one sweep of light in the accent colour.
- The row the arrow takes gets one sweep in the pink detour colour.
- No sweep plays as the panel comes in, while the window is hidden or catching up, in combat, or with reduce motion on.
- With reduce motion on or in combat, the breath stops. The bar, glow and rule stay.

The client runs each animation. Nothing runs per frame. The same switch turns the look off.

## One color scheme

The user's rule (2026-12-03): the route color is the main route, the On the way color (pink, cyan against a route color near pink) always means On the way work. One question, `Course.Look(role)` (Core/Course/Colour.lua), answers for every surface. A surface never keeps a verdict of its own.

| Surface | Color |
|---|---|
| The guide's goal: its map area, and its dotted line while the arrow is on it | The route color (the arrow's color) |
| An On the way line's map area and mark, whether or not the arrow is on it | The On the way color (the theme's `detour` token: each skin's `faction` pink, or cyan against a route color near pink) |
| The On the way block: bar, header rule, header words, edge, a faint shade behind the rows | The On the way color |
| The row the arrow leads to: its stripe | The On the way color |
| The dotted line (route line, trail dots) | The On the way color only while the arrow is on an On the way line (`Course.Colour()` is `line`: taken by itself or picked by a click), else the route color |
| The arrow | The On the way color while it leads to an On the way line, at every distance. The near color stays for the arrival ring. |

- A corpse run, a point set by hand, a trip, the guide's own goal and a click on it use the route color. So do death and a flight, while the list hides its rows.
- A color the player gave the arrow (`nav.arrowColor`) keeps the arrow's body. The line then shows on a thin ring round the arrow, and on the map's dotted lines. A color the player gave a surface of its own (`nav.walkColor`, a `nav.dotColor` tint) wins on that surface.
- The route color is the arrow's color, whatever the scheme makes it: gold in Dusk, blue in Tokyo Night. The routing report names the color that is drawn.
- The On the way color is pink where pink is at least `Theme.DETOUR_CHOOSE` (60) degrees of hue from the route color, which is nearly every theme. Against a route color near pink (a pink accent, Lanterns' Dusk Rose, the Paladin and Death Knight colors, Vellum's dark red, a violet or a pink arrow color of the player's own) it is cyan (`Theme.DetourFor`, one rule that makes the `detour` token). It keeps the pink's lightness and chroma, so Vellum's dark plum becomes a dark teal. Two colors only: more hues clash with the gain green, the warning amber, the danger red and the dungeon violet. A route color with no hue (grey, white) leaves the pink alone. The color also pops: a muted pink (Umbra's) is lifted to an OKLab chroma of 0.10, and the color moves in lightness until it has 4.5:1 contrast on the window's ground (`Theme.DETOUR_MIN_CHROMA`, `Theme.DETOUR_CONTRAST`). The pink and the route color are told apart by hue, not by lightness: both are bright on a dark ground.
- With both switches off (`fork.onTheWayToast`, `fork.onTheWayList`) the maps and the panel keep the older accent.
- Green marks gains only. Dimmed rows are off the route.

The routing report says what color each surface got and why (`UI/RoutingReportColours.lua`, fed by `Course.Paint`), and for each On the way row whether the arrow took it and, if not, why not (the weighing of Take nearby objectives, `RR.WhyObjective`). Scenario rule `on-the-way-areas-are-pink` checks the maps.

The map layers draw the area of the line the arrow leads to from the list's lead row (`wayLead`), not from the list's first row, so a line picked from the middle of the list keeps its area.

## In the Atlas layout

Atlas puts the list on a card above the window with one line a row. A row keeps its second line (`waySub`, "On your way, 12 s more") under the first, because that line is the list's point. A row with no such line, and every row of HopHopQuest's own While you're here list, keeps Atlas's one line. Right-click still dismisses a row. The check is `Core.wayLine` in `HopHopQuest_Skins/Layouts/Atlas/Atlas.lua`; the test is in `tests/atlas-cards.test.js`.

The heading names the goal the work is on the way to: "On the way · → Witchwing Talon" in the Standard window, "ON THE WAY · → WITCHWING TALON" in Atlas. One function builds both (`UI.WayHead`, from `Engine.WayTo`); Atlas passes its capitals as the `fold` argument. A long goal is cut at a word, and a goal that cannot be cut, or no goal, leaves the label alone. A layout that sets its own heading marks the panel `psHeadOwned`, and the Standard window leaves the text to it.

The card's heading keeps the On the way color of the block: Atlas sets its caps heading in the muted color, then asks `UI.WayFx.PaintLabel` for the On the way color, so the heading is the same color whichever painted last.

## Still to do, quiet

Two rules keep the Still to do block quiet: the close hold (`UI/CloseHold.lua`, shared with two other cards) and the rule that hides rows not worth it (`UI/StillHush.lua`, `Hush.Shows`). Both layouts read them.

- The × on the Atlas card hushes the Still to do rows. It used to close the card for the step only, so each step brought it back. The rows stay shut until a row shows that the block did not hold: a quest with no verdict, or a quest worth it. A quest that goes away, or a worth that falls, brings nothing back. The hush is kept per character. When the rows come back, the heading says why ("Still to do · new quest left behind", "Still to do · now worth it") until the step changes. The block's Along the way rows are not part of the hush. A block that holds only Along the way rows still closes for the step. The Standard window has no ×, so it never hushes.
- A row that is not worth it does not show: no row, no fold line, no count. A list of work the player is told to leave nags like an unfinished to-do list. The quest stays in the log, and its row shows by itself once the trip pays. A row with no verdict always shows. With no row to show, the block is gone. The verdicts come from the `fork.worthIt` switch.

The test is `tests/still-to-do-quiet.test.js`.

## The × on the cards holds

Three Atlas cards share one close rule, `CloseHold` (`UI/CloseHold.lua`): Still to do, On the way and Optional. The × hushes the rows the card held. The card stays shut until something real changes.

| Card | A new row is | Heading when it returns | A row forgotten after |
|---|---|---|---|
| Still to do | a quest the block did not hold, or a quest that became worth it | new quest left behind, now worth it | 120 s |
| On the way | an objective the card did not hold | new work | 120 s |
| Optional | a goal the card did not hold (each step has its own goals) | new work | never |

A row that goes away, or a worth that falls, brings nothing back. A row that is away for longer than its grace counts as new when it returns, so an On the way row you walked past comes back. The Optional card keeps its close when you visit the step again. The hold is kept per character. The heading names the reason until the step changes. A card that holds nothing the × can hush still closes for the step. The Standard window has no ×, so it never hushes. The test is `tests/close-hold.test.js`.
