---
section: contributors
---
- A scripted rename of the project name: `node tools/hophopquest.js rename plan|apply|check`, its map
  in `tools/rename/map.json`, and the guide in `docs/RENAME.md`. It changes nothing until a chunk runs it.
- The rename script also keeps the maintainer's later changes cheap to merge
  (`rename mirror` and `rename link`), rewrites old patches (`rename patch`),
  and the play zip script renames the maintainer's data packs once the addon
  folders carry the new name.
