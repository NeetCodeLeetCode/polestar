# Routing scorecard

The scorecard turns a pasted routing report into a few numbers. The numbers show if the routing gets better over builds. The tool runs offline on a text file. It changes nothing in the addon.

## Score a report

1. Copy the routing report in the game. Use the guide menu row Copy routing report or `/hophopquest routing`.
2. Save the text in a file, for example `report.txt`.
3. Run the tool with the build hash of the addon you played.

```sh
node tools/score-report.js report.txt --build 0628446bf
node tools/score-report.js report.txt --build 0628446bf --log scorecards.jsonl --md scorecards.md
node tools/score-report.js --history scorecards.jsonl
```

The tools also read the session log's saved file, `HopHopQuest_SessionLog.lua` (docs/SESSION-LOG.md). Each session is scored as one report that holds every change of the session. `--session <n>` scores one session.

```sh
node tools/score-report.js HopHopQuest_SessionLog.lua --log scorecards.jsonl
```

The report has no build hash. If you do not pass `--build`, the build is `unknown`. Words around the report in the file are ignored. The tool reads from the title line to the end of the Log block. Give `-` as the file to read standard input.

With `--log`, the tool adds one JSON line for each report. If the log already holds the same report under the same build, the tool skips it. With `--md`, the tool writes the log as a Markdown page: totals for each build, then each report.

## The numbers

| Line | Meaning |
|---|---|
| Arrow changes | How often the arrow moved. Counted by who moved it (you or the addon) and by kind (guide, objective, trip, picked, held). |
| Flips | The arrow went from target A to target B and back to A. The move that came back gets the blame. |
| Off the guide's goal | Seconds the arrow pointed somewhere other than the guide's own goal. Split into the addon's moves and your moves (your trips and picks). |
| Arrow now | The planner's gap, in seconds, between the arrow's target and the guide's goal. |
| Next stop | The place chosen, its XP a minute, and how far it leads the runner-up. If a Next stop trip runs, the trip time against the guide's goal time. A trip is worse than the guide when it is farther and either the guide still fits the level or the guide's goal is on the same map. |
| Held or stuck | A step that is done but does not advance. A step with work and no guide goal. A session with no XP and no quest for five minutes. A Course decision kept for ten polls or more. |
| Moved by | Guide changes and step changes, by you or by the addon. |
| Errors | Lua errors, and log lines that are not an unknown event. |
| Flags | The lines above that need a look, in one sentence each. |

## Limits

- A pasted report covers a few minutes. The arrow log keeps the last 40 changes. Compare builds over many reports, not one. A session from the session log covers the whole session.
- An entry with no arrow ends the target before it. If the log holds none, the last target runs until the moment of the report.
- A flip can be right. A new quest in reach can change the best target.

## What the report lacks

The tool lists these under "Missing from the report". Each one needs a new report line. No line is added without a decision.

- The guide's own XP a minute at a Next stop look. Without it, the tool compares seconds, not XP.

Reports from before the build stamp lack two more. For these, pass `--build`, and a replay in the simulator cannot use the quest history.

- The build. A report now holds `Build stamp:`, the TOC field `X-Build`. The repository holds `dev`. The step that builds a test zip must write the commit hash there.
- The finished quests. A report now lists them as ids and ranges under `Finished quests:`.

## For tool authors

`tools/lib/routing-report.js` reads a report into data. `tools/lib/report-score.js` scores that data. A tool that replays a report in the simulator uses the same reader.
