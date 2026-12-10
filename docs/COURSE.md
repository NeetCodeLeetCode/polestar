# The Course

The Course is the one door for the fork's planned moves of the arrow and of the step on screen. It is new code in
`addon/HopHopQuest/Core/Course/`. The design is in the project notes (routing architecture, 2026-11-28).

## What exists now

- `Course.Move(who, what, arg, why, apply, alive, detail)` runs a planned write and records it with what the planner weighed.
- `Course.Note(who, why, detail)` records an answer that moved nothing.

## Who moves

| Who | What | Where |
|---|---|---|
| reorder | the step on screen | `Own.orderTake`, `Own.orderRelease`, `Own.orderTick` |
| aim | the goal the arrow leads to | `Own.hereAutoTake`, `Own.hereAutoRelease` |
| trip | a place the arrow is led to | Next stop by itself (`NSC.Auto`) and the trip that goes on after the guide's goal |
| player | any of the three, by a click | `Engine.AimWhileHere`, the Next stop Go button |

The player is never refused. A release always runs.

## The claim

If `fork.courseClaims` is on, one planner at a time holds the arrow. A second planner that moves while the first holds
it is refused, and its write does not run. A claim ends when the holder lets go or when its move is gone: the
planner's `alive` check says so, however long that takes. A trip of minutes keeps its claim, so no other planner moves
the arrow under it. Only a claim with no check ends after `Course.CLAIM_SECS` (60 seconds). When the same planner
moves again (the arrow from one line to the next), the new claim keeps the step's claim it rode on. The switch is on by
default. With it off, every planner moves as before and the log shows who held the arrow at the time.

A trip ends only by its owner, the player's Back or its arrival. A step change does not end it (`Nav/Nav.lua`, the
`STEP_CHANGED` handler); a target of the player's own, a goal click or another guide still does.

While a trip or a point of the player's own holds the arrow, every planner and the On the way list measure "on the
way" to where the arrow leads (`Own.hereHeading`, `Own.headingHeld`), not to the guide's goal behind it. The guide's
next stops are then left out of the planner's chain.

`Course.Blocker(who, what)` is the one rule for a refusal. `Course.Move` uses it, and a planner asks it before it
weighs, so it does not ask again at every poll while another planner holds the arrow. A line that the arrow takes
(`aim`) rides on the step that the reorder shows (`view`). The step stays on screen, and the reorder measures no walk
away while the arrow leads to the line. When the line goes, the step's claim is back. In one poll the reorder moves
first, the guide is evaluated, and then the arrow weighs its lines (`Own.plannersTick`). So a line is always taken for
the step on screen now.

## The player's Back

Every "Back to the guide" the player presses goes through `Nav.BackToGuide`, which fires `NAV_BACK`. `Course.Back`
records it. Until the player's level or zone changes, `Course.Move` refuses every planner's trip (`what` "trip", `who`
not "player"), with the claims on or off. Time alone never ends the hold; Recalibrate does. `Course.BackHolds()` says
whether it holds. The player's own Go is never refused. The hold is kept for the character, so a `/reload` keeps it.
`Nav.BackToGuide` fires `NAV_BACK` even when nothing holds the arrow, because a trip that waits for the guide's goal
holds none. Next stop drops that waiting trip when it hears the Back.

## Trips while the player cannot act

`Course.TripWaits(who)` is the one rule for every planner's trip. It returns "back" while the Back holds. It returns the
reason from `Course.Busy()` while the player is dead, in an instance, on a flight, on a timed quest, escorting, casting
a Hearthstone, in combat (`Compat.InCombat`) or while HopHopQuest is paused. `Course.Busy()` reads `Engine.Busy()` and adds the pause.
The arrow's takes, the step reorder and the list read `Engine.Busy()`, the same reasons without the pause. One
reading of a fight (`Own.fighting`, which reads `Compat.InCombat`) serves every planner, so none disagrees with another.
The scenario rule `no-planner-move-in-combat` holds them to it. `Course.Move` refuses a planner's trip for either reason. A trip by itself, a trip that goes
on after the guide's goal, and each next pick-up all wait the same way.

`Engine.Busy()` also returns "group wait" while the live step waits for a party member (`Engine.GroupWaits`). A goal done
for the player that a member still needs holds the live step (Quests/Party.lua, `party.waitForGroup`). A ready hand-in the
group holds counts too. The step reorder then hands its shown step back to the live step. The arrow lets go of a line it
took. No trip starts. The guide's own arrow then leads to what the member still needs. The scenario rule
`group-wait-holds` checks this.

With a party member nearby and `fork.partyOneRoute` on, the party keeps one route (`Quests/PartyRoute.lua`). This is not
a busy reason, so cards still show. The step reorder shows the guide's own order. The arrow takes only lines of quests a
member nearby has, and pick-ups. Next stop asks before a trip or a guide switch (`NSC.PartyAsks`). The scenario rule
`party-one-route` checks this.

## Cards on the guide window

`Busy.CardWaits(kind)` in `Core/Busy.lua` is the one rule for when a card may show. A card waits while HopHopQuest is
hidden or paused, in combat, on a flight, while `Busy.Why()` gives a reason, or while another card is up. A card of the
same `kind` is the caller's own and does not count. Next stop, Route advice, the dungeon offer, the first-login reroute
card and the class quest heads-up read it. `Busy.Later(key, fn)` runs `fn` once the cards may show again.

## Recalibrate

`Course.Reset()` forgets the claim, the Back, the rests and the walk-away counts. A trip under way keeps its claim,
because Nav still leads to it. `Engine.Recalibrate` calls it before its planners choose again, so the step and the line
they choose keep their claims.

## The head

`Course.Head()` tells where the Course leads the player now and why: who moved, what it set, since when, its reason, and
what it wrote (a step, a quest, a goal kind, a line, the yards). It is a copy of the holder's last move. It does not
depend on the log or on the claims switch. A source, the report and the Standing offer read it; nothing writes to it.

## The colour

`Course.Colour()` (Core/Course/Colour.lua) says whether the arrow leads to an On the way line: `"line"` or `"normal"`. It
reads live state, so it is never out of date. `Course.Owner()` names what the arrow is on: `hold` (a corpse run), `point`
(a point set by hand or a trip), `took` (a line the arrow took), `picked` (a row the player clicked), `guide` or `none`.
The arrow, the map's dotted trail, the walk line of the maps and the minimap, and the list's row stripe all ask the same
rule. A new surface that wears the pink calls `Nav.OnLine()` or `Nav.LiveRGB`. It does not keep a verdict of its own.
The event `COURSE_COLOUR_CHANGED` tells a surface that paints once to paint again.

## Add a planned move

If your change picks where the arrow or the step goes, call `Own.move` (in `Engine.lua`) or `Course.Move`. Do not
write `aim`, `pin` or the arrow's override yourself.

`tests/course-writers.test.js` lists every write of the arrow and the step by file and function. A new write fails the
test. If the write is the player's own word or the maintainer's code, run the test with `COURSE_WRITERS_UPDATE=1` and
commit the new list in `tests/fixtures/course/writers.json`.

## Standing

`Course.Standing` (Core/Course/Standing.lua) is where the level facts of a guide are read once: `Level` says "ahead",
"in", "top", "past" or "outgrown". `Fits` ("in" or "top") says that the guide is the plan, so its zone comes first for
Next stop. `Behind` ("past" or "outgrown") says that the guide for the level is weighed against it. No caller compares
levels itself, so no level falls between the two rules. `InReach` says whether a guide may start a character (the
returning-character pick, Core/Reroute.lua). `Leads` says whether the open guide leads on in the zone the player stands in (the Next stop card
hides while it does). The routing report prints `Course standing` for the open guide. No writes. The Start guide card
and the rejoin card still render their own text from the picks of Reroute.

## The decision log

The Course keeps the last 32 decisions. A decision is a move that ran, was refused, failed or released, or an answer that
moved nothing ("kept"). Each entry holds:

- who decided, what it moved, the result, and who held the arrow at the time;
- the offers it weighed: the source, the id (`q:<quest>` or `s:<step>`), the XP value, the work seconds, the seconds of
  walking, the score, the score after one of the guide's next stops (chain), the place in the order chosen, and whether
  the offer won, lost or was held;
- the numbers of the choice as a whole (the best score, the trigger and release levels, the seconds the best order saves);
- what it wrote: the step, the quest, the goal kind, the yards to it, or "went back to the guide".

A planner that gives the same answer poll after poll folds into one entry that counts the polls, so the ring keeps the
moves. A planner passes its numbers in the `detail` table. The Course copies only numbers and words from it.

A planner that is asked twice a second passes `detail` as a function instead, with its argument: `Course.Note(who, why,
fn, nil, arg)`. The Course calls `fn(arg)` for a new entry and, for a repeat, at most every `Course.DETAIL_SECS`. The
repeat stores the number `time()`, not a clock string. `Course.Clock(entry)` writes the string when the report asks.

## Live order

`fork.liveOrder` (My features, off by default) builds the order of the next goals from the character as it is now.
It is the step reorder's poll and hold rules with two changes: a unit is one goal of a step, and the solver is
`Core/Course/Solve.lua`. Solve moves runs of one to three goals to better places, starting from the guide's order.
It scores an order by the seconds an XP point waits, keeps each quest's accept before its work and its work before its
hand-in, keeps the log under its room, and takes no longer in all than the guide's order. The guide's order wins every tie.

- The window is the open goals, up to `Solve.MAX`, of the steps from the live step on that can move. A flight, hearth, level
  wait, training step, escort, timed quest, group question, `when` or `skipto` step, or another continent ends the window.
- The arrow leads to the best order's first goal. Its step goes on screen with the reorder's view, and the guide's order
  state keeps that goal (`lead`, read by `Own.liveLead`), so `findWaypoint` leads to it on that guide's tab only. The guide, its steps and its saved progress never change.
- Walks are timed at the speed the player keeps on land when `fork.landSpeed` is on.

## The report

The routing report prints a Course section: the switches, the head and the decisions, newest first, each with its
numbers, its offers (with why one lost) and what it wrote. The head line says where the arrow leads and why. Clear
routing report forgets the decisions and keeps the head.

## Who caused a change

`Core/GuideLog.lua` keeps the last 40 guide changes and the last 40 step changes. Each entry says who caused it:

- `click`: the outermost HopHopQuest code on the call stack is a window, widget or map (UI, Theme, Maps, Lookup, QoL).
- `command`: the outermost code is `Core/Commands.lua`, a slash command or a key binding.
- `auto`: the outermost code is `Core/Init.lua`, so a game event or a timer ran it and you gave no input.

The entry also keeps the first three HopHopQuest lines of the stack (`via`) and the caller's reason, if it set one with
`GuideLog.Because(text)`. The stack is read once per change, not per frame. The arrow log (`Nav/ArrowLog.lua`) says the
same for each arrow change. All of it follows the switch `fork.routingReport`.

## What the player did

`Core/PlayerLog.lua` keeps the last 24 actions the player made by hand, each with a plain verdict against the guide's plan.
Back, Next and step picks, a skip, a tick, a quest that entered the log without auto-accept, a quest that left it with no
hand-in, and a guide opened by hand each make one entry. A step or guide change the addon made on its own is never an entry.

Each verdict has one class: `plan` (matches the plan), `view` (a look only), `choice` (the player changed the plan on purpose)
or `off` (no open guide takes it). `PlayerLog.Verdict(kind, facts)` is a pure function, so one rule words every kind. The report
opens with a "Player actions vs plan" block (`UI/RoutingReportPlayer.lua`): counts by class, how far the view stands from the
live step, a run of Back or Next presses, and the last 12 actions. The session log writes each action as a `player` event.
Auto-accept calls `PlayerLog.Auto(q)` before its own accept, so a quest it took is not a player action.

## The quest timeline

`Core/QuestTimeline.lua` keeps the last 120 quest lines, each with a clock time: an accept (by auto-accept, or by hand with the
guide's verdict), a hand-in (by auto turn-in or by hand, with the XP), a quest that left the log with no hand-in, a quest that
became ready, and each objective that moved (a kill, a looted quest item, a counted objective). Objective lines come from a diff of the
quest log half a second after a burst of log updates. The report prints a summary and the last 40 lines. The session log writes
every line as a `quest` event.

The copy report cuts no line. `UI.Report.Details({ full = true })` turns the cut off and takes the last 100 debug lines, each
with its clock time. The bug report for Discord keeps its limits.

## What the polls cost

`Course.Stats` keeps one row per job: runs, total and longest milliseconds, and runs over 4 ms. A timing is two clock
reads and a few additions, with no table and no string. The report prints the rows as "Planner cost". The jobs now are
the reorder poll, the While-here poll, the live solve and the live answers kept from the last solve.
