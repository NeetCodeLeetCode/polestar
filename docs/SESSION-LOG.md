# Session log

The session log keeps a whole play session for the offline tools. A pasted routing report holds a few minutes: the arrow log keeps the last 40 changes. The session log keeps every change of a session of many hours, and a full routing report at the moments that matter.

## What it keeps

- A timeline line for each arrow change, guide change and step change. Each line is the change line of the routing report without its time.
- A timeline line for each Next stop card, level, accepted quest, handed-in quest, death, zone, flight and mark.
- A timeline line, kind `addon`, each time the way the addon works beside another addon changes, and each failed call into one (`docs/ADDON-LOG.md`). A new session first writes the lines noted at the login.
- A full routing report, called a snapshot, at these times:
  - ten seconds after the session starts, then every 10 minutes;
  - on a guide change, a Next stop card, a level and a death;
  - when the arrow turns back to a target that it left less than 120 seconds ago;
  - right away on `/hophopquest mark`;
  - at logout and at `/reload`.

An event snapshot waits until 120 seconds after the last snapshot. A snapshot never runs in combat. It waits for the end of the fight. The Planner cost section of the routing report shows the cost of each snapshot on the row "session log snapshot".

## Where the file is

The log is the folder `addon/HopHopQuest_SessionLog`. HopHopQuest loads it on demand when the switch is on, so the log costs nothing when the switch is off. The folder has a saved file of its own:

```
World of Warcraft\_forever_\WTF\Account\<account>\SavedVariables\HopHopQuest_SessionLog.lua
```

The game writes the file when the player logs out or types `/reload`. A game crash loses the part since the last write.

## No names

HopHopQuest's own saved file holds the names of the account's characters. The session log does not share that file. Each line and each snapshot goes through `RoutingReport.Scrub` before the log keeps it. The file holds race, class, level, zones, ids and HopHopQuest's own words. It holds no character name, realm, guild, party member, pet, alt or chat.

## Limits

| Limit | Value |
|---|---|
| Timeline lines in a session | 12000. The oldest go first. |
| Snapshots in a session | 100. The oldest go first. The first snapshot stays. |
| Sessions in the file | 6. The oldest go first. |
| The whole file | 10 MB. The oldest sessions go first, then the oldest snapshots and lines. |

A `/reload` within 5 minutes by the same race and class, at the same level or higher, continues the same session.

## Read the file

1. Copy the file out of the SavedVariables folder.
2. Run the tools on it.

```sh
node tools/session-log.js HopHopQuest_SessionLog.lua --out session-files
node tools/score-report.js HopHopQuest_SessionLog.lua --log scorecards.jsonl
node tools/check-report.js HopHopQuest_SessionLog.lua
```

`tools/session-log.js` writes a folder for each session: `timeline.txt`, `whole-session-report.txt` and one `report-<n>-<time>.txt` for each snapshot. `tools/score-report.js` scores each session as one report that holds every change of the session. `--session <n>` scores only the n-th session, counted from 1, oldest first.

## For tool authors

`tools/lib/session-log.js` reads the file. It reads the Lua table syntax that the game writes and never runs the file. `sessionReport(session)` gives the last snapshot with its change blocks and its "Who moved things" line rebuilt from the whole timeline. `tools/lib/routing-report.js` reads that text like a pasted report.

In the addon, each new entry of the arrow log, the guide and step change logs and each Next stop card fires `ROUTING_LOGGED(kind, entry)`. `RoutingReport.ArrowChangeText`, `GuideChangeText` and `StepChangeText` write the text of an entry. The report's change blocks and the session log use the same functions.
