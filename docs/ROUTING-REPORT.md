# Routing report

The routing report explains why the arrow and the guide chose what they did. The guide menu row Copy routing report and `/hophopquest routing` open it in the copy window. Clear routing report and `/hophopquest routing clear` forget its history. Both ask first in the shared dialog (`RoutingReport.AskClear`). Only Clear in the dialog forgets anything.

Every new routing feature must show its state in the report. Follow the steps below.

## Add a report line

1. Create a new file `addon/HopHopQuest/UI/RoutingReport<Name>.lua`. Add it to `UI/UI.xml` after `RoutingReport.lua`.
2. Register a section with `UI.RoutingReport.AddSection(name, fn, place, opts)`.
   - `fn(add)` calls `add(line)` for each line.
   - `place` is `"top"` for what the player did, `"before"` for the arrow and the guide, `"debug"` for the output of a debug command, or `"after"` for everything else. Lines with `"after"` print above the routing settings. Lines with `"debug"` print below the details.
   - `opts.hand = true` keeps the section out of session log snapshots. Use it only for a read that costs too much to repeat.
   - The section becomes one tagged block. Its tag is `RoutingReport.Tag(name)`.
3. Read state from a getter. The report never computes a choice again. Log the choice where it is made, and print the log.
4. Write only ids, numbers, map positions and place names. Never write a quest title, a character name, a realm, a guild or chat text. `RoutingReport.Scrub` is a second guard, not the first.
5. Use `UI.ReportFormat` for numbers: `fixed`, `percent`, `yards`, `clock`, `ago`, `point`, `away`. Use `UI.RoutingReport.StepName(step)` for steps.
6. If a line says why something lost, name the rule and the numbers, for example "scores 2.1 a minute, under the 3.0 it takes at".

A section that raises an error is named inside its block, and the other sections still print.

## Tagged blocks

Every part of the report is one block between two tag lines. A reader cuts the report into parts without knowing its wording.

```
HopHopQuest routing report
Format: tagged blocks, each from [begin <tag>] to [end <tag>]
[begin arrow]
Arrow target: ...
[end arrow]
```

- A tag is lower case words joined by "-", for example `next-stop` and `live-order`.
- Blocks never nest. A block with no lines is left out.
- `RoutingReport.Scrub` never changes a tag line.
- The `log` block (the last debug lines) is always last.
- `tools/lib/routing-report.js` reads the blocks into `r.blocks`, a map from tag to lines.

Build a new part with `UI.RoutingReport.Block(tag, add, fn)`. Do not write tag lines by hand.

## Debug outputs in the report

The report carries the output of these debug commands. The commands still work alone.

| Block | Command | Source |
| --- | --- | --- |
| `party` | `/hophopquest party debug` | `Party.Debug` |
| `perf` | `/hophopquest perf report` | `Perf.ReportText` |
| `login` | `/hophopquest perf login` | `LoginTimes.Lines` |
| `memory` | `/hophopquest memory`, without the garbage collection | `Compat.AddonMemory` (only in the report the player opens) |
| `addons` | none (the addon log) | `Core/AddonLog.lua` |
| `log` | `/hophopquest debug` lines | the rolling debug log |

To add a debug command, add a section with place `"debug"` in `UI/RoutingReportDebug.lua`. Read the command's own lines, so that the command and the block always agree.

## Add a clearer

If your section keeps a history, call `UI.RoutingReport.AddClearer(name, fn)` in the same file. `fn()` must forget only what the report shows. It must not change the arrow, the guide or a setting.

## Switches

The report, its menu row and `/hophopquest routing` share the fork switch `routingReport` (docs/FORK-FLAGS.md). Clear routing report shares it. A new report line needs no switch of its own: it prints only while the report is on. A new command or menu row of your own needs its own switch.

## Logs that exist

| Log | File | Cleared by |
| --- | --- | --- |
| Arrow changes with the event behind each | `Nav/ArrowLog.lua` | arrow log |
| Next stop looks and the places weighed | `Core/NextStopLog.lua` | Next stop looks |
| Recalibrate count, last objective and step-order weighings | `Engine.RoutingState` | arrow weighings (`Engine.ClearRoutingHistory`) |
| The last line the arrow took, its toast and how it ended | `Core/OnTheWay.lua` | on the way (`OnTheWay.ClearLast`) |
| Every notice that left the guide's way (the last 30): what it suggested, its reason code and numbers, whether the advisor's words were on it, and how it ended | `Core/Advice.lua` | advice (`Advice.ClearLast`) |
| What each surface of the route drew (areas, marks, dotted line, the On the way block and stripe): its color and why | `Course.Paint` in `Core/Course/Colour.lua` | colours (`Course.ClearPainted`) |
| Each open objective of the quest log: whether it shares a creature with the arrow's goal, and why its line shows, was taken or is not shown. Shown lines come first, then the nearest places, up to 12 rows. A line held back for mob level says that level | `Engine.SharedWork`, `UI/RoutingReportShared.lua` | nothing (a state read when the report opens) |
| How the addon meets other addons: which ones it found, the latest state of each bridge (TomTom, Shortest Path Forever, Questie and more) and every failed call into one, with problems first (`docs/ADDON-LOG.md`) | `Core/AddonLog.lua`, `UI/RoutingReportAddons.lua` | other addons (`AddonLog.Clear`) |
| The run speed now, the speed kept on land and the speeds the travel planner counts for its walks | `Nav/LandSpeed.lua` | nothing (a state, not a history) |

## The session log

The session log (docs/SESSION-LOG.md) keeps each new entry of the arrow log and the change logs for a whole session. A log that adds an entry fires `ROUTING_LOGGED(kind, entry)`. The text of an entry comes from `RoutingReport.ArrowChangeText`, `GuideChangeText` or `StepChangeText`, the same functions that the report's change blocks use.

## Tests

Add a Node test next to `tests/routing-report-detail.test.js`. It loads `Nav/Nav.xml` and `UI/UI.xml` with the fakes of `tests/lua/stub_ui.lua`. Test the line text and the clearer.
