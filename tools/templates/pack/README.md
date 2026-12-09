# {{title}}

A community addon for HopHopQuest, the leveling guide addon for World of
Warcraft: Forever, by {{author}}. It is a separate addon with {{author}}'s own
guides; it is not made by HopHopQuest.

## For players

1. Install HopHopQuest first.
2. Download `{{folder}}-<version>.zip` from this project's releases and unzip
   it into the game's `Interface/AddOns/` folder, next to `HopHopQuest`.
3. Restart the game. Its guides appear in HopHopQuest's guide menu
   (`/hophopquest guides`) under Community guides; Options > Community guides
   (`/hophopquest packs`) turns the addon on or off.

Credits: {{author}}. Licence: {{license}} (see `LICENSE`).

This addon is supported by {{author}}, not by HopHopQuest: report its problems
here.

## For authors

This addon is built from a pack: a folder with a `pack.json` and `.guide`
files. This pack was started with `hophopquest new`, which needs an empty folder: for
your next pack, run `hophopquest new` first and `git init` in the folder after
(a folder holding only `.git` counts as not empty).

You need Node 24 or newer, Lua 5.1 and a HopHopQuest clone with `npm link`
run in it (`hophopquest doctor` checks all of it), and `forge` built in the
clone (`cargo build --release -p forge` in its `rust/`) on your PATH. From
this folder:

- `hophopquest find <text>`: look up quest, NPC, object, item and guide ids, and
  the inn and flight point names `sethome`, `hearth`, `getfp` and `fly` take.
- `forge guide lint`: check the guides (in VS Code: the default build task).
- `hophopquest playtest`: play every guide to the end in the real addon.
- `hophopquest dev`: copy the pack into the game's AddOns folder while you work.
- `forge release pack`: write the release zip to `dist/`.

HopHopQuest's source describes the guide format on one page in
docs/GUIDE_CHEATSHEET.md, in full in docs/GUIDE_FORMAT.md, and packs in
docs/GUIDE_PACKS.md (what a community addon is, what the tools require, what is asked
of authors) and docs/PACKS.md (the full handbook). Start from
`guides/example.guide`.
