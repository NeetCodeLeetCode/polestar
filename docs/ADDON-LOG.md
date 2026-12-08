# Addon log

The addon log records how the addon meets other addons. A routing report or a session log then shows which addons were there, how each integration stands, and every call into another addon that failed.

The switch is `fork.addonLog` (My features, on by default). Off, nothing is noted.

## What a line is

A line is a state, not an event. A bridge states its state each time it looks. The log writes a line only when the words for that addon and topic change. A bridge can call it from a frame loop.

```
TomTom · waypoint · mirrors the target
TomTom · waypoint · PROBLEM · call failed: Interface/AddOns/TomTom/...
```

Each line has the addon folder name, a topic, an optional `PROBLEM` mark and one plain sentence. The log keeps the last 80 lines and the latest state of up to 60 addon and topic pairs.

If one topic changes more than 6 times in 60 seconds, the log writes one line that says so and then holds back that topic's lines. The report shows the latest state. This pattern is the sign of two addons that fight over one thing.

## Where it shows

- The routing report block `Other addons`: a summary, the addons the addon looked for, the latest state of each topic (problems first), and the lines with clock times.
- The session log kind `addon`. A new session first writes the states noted at login, marked `noted before the log began`.
- `/hophopquest routing` and the Clear routing report button use the same block.

The block holds addon folder names, ids and the addon's own words. It holds no character name.

## What calls it

One door writes the log: `Core/AddonLog.lua`.

| Call | Use |
|---|---|
| `AddonLog.Note(addon, topic, text, problem)` | State the state of one integration. |
| `AddonLog.Call(addon, topic, fn, ...)` | Call into another addon. A failure becomes a problem line and never stops the caller. |
| `AddonLog.Present(addon, present)` | `Compat.AddOnPresent` calls it when the answer changes. |

The log also notes every call the game blocks from any addon (`ADDON_ACTION_BLOCKED`, `ADDON_ACTION_FORBIDDEN`), with a mark for the ones that are not ours.

`tests/addon-log.test.js` fails when a file outside `Core/AddonLog.lua` writes its own `ROUTING_LOGGED("addon", ...)`, when a bridge file stops using the log, or when a file calls into another addon with a bare `pcall`.

## Bridges that report

TomTom (waypoint, stand-in, follow), Waypoint UI, Shortest Path Forever (hand-off and its API), the `/way` command, Spoken Quests (the wait), Leatrix Plus (quest automation clash and its window), Questie (tracker captions), Baganator and BagSmith (corner widgets), EllesmereUI and ErgoBars (skin), the nameplate CVars the addon lends, and which named addons are installed.

A new bridge adds its lines through the same door. Add its file to `BRIDGES` in `tests/addon-log.test.js`.
