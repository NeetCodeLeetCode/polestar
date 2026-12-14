# Polestar Client: the folders HopHopQuest 0.4.3 no longer ships

HopHopQuest 0.4.3 folds the release zip from 45 addon folders to 22 (#3507). The
folders below were their own addons up to 0.4.2.2; from 0.4.3 their files are
inside `HopHopQuest`, `HopHopQuest_Guides_Alliance`, `HopHopQuest_Guides_Horde` and
`HopHopQuest_Skins` (a new folder in the zip). The game loads a folder that is still in `Interface/AddOns`,
so an update must delete them. The same list is `FOLDED_ADDONS` in
`rust/crates/forge-release/src/addons.rs` and `tools/lib/dsl/project.js`, and
`FOLDED` in `addon/HopHopQuest/Core/Data.lua` (HopHopQuest names any left installed at
login; `hophopquest install` deletes them).

| Folder | Now in |
|---|---|
| `HopHopQuest_Looks` | `HopHopQuest/Theme/Looks/` |
| `HopHopQuest_SkinAPI` | `HopHopQuest/Theme/SkinCheck.lua` |
| `HopHopQuest_TabStyles` | `HopHopQuest/UI/TabStyles/` |
| `HopHopQuest_Experimental` | `HopHopQuest/Experimental/` |
| `HopHopQuest_Layout_Atlas` | `HopHopQuest_Skins/Layouts/Atlas/` |
| `HopHopQuest_Skin_Vellum`, `HopHopQuest_Skin_Lumen`, `HopHopQuest_Skin_Beacon`, `HopHopQuest_Skin_Aurora`, `HopHopQuest_Skin_Hairline`, `HopHopQuest_Skin_Umbra`, `HopHopQuest_Skin_Waymark`, `HopHopQuest_Skin_Lanterns`, `HopHopQuest_Skin_Sheen`, `HopHopQuest_Skin_Atlas` | `HopHopQuest_Skins/Skins/<Name>/` |
| `HopHopQuest_Guides_Human`, `HopHopQuest_Guides_Orc`, `HopHopQuest_Guides_Dwarf`, `HopHopQuest_Guides_NightElf`, `HopHopQuest_Guides_Scourge`, `HopHopQuest_Guides_Tauren`, `HopHopQuest_Guides_Gnome`, `HopHopQuest_Guides_Troll`, `HopHopQuest_Guides_Skyborne` | `HopHopQuest_Guides_Alliance/` and `HopHopQuest_Guides_Horde/` (`Guides_<Race>.lua`, `Legs_<Race>.lua`) |
| `HopHopQuest_GroupFinder` (folded later, since Group Finder is on by default) | `HopHopQuest/GroupFinder/` |

## Never deleted

- `HopHopQuest_Skin_Example`, the Skin API's example: it never ships, a skin author
  copies it in by hand. Its TOC says `## Author: HopHopQuest`.
- Every other `HopHopQuest_Skin_*` (and `HopHopQuest_Layout_*`) folder: skin and layout
  addons by other authors, named so by the Skin API's convention
  (docs/skins/publishing.md).
- `HopHopQuest_Recorder`, which ships in its own zip.

## What the Client does today (0.1.8)

`apps/client/src-tauri/src/addons.rs`: on an update, `installed_folders` takes
every `HopHopQuest` / `HopHopQuest_*` folder (but `HopHopQuest_Recorder`) whose TOC says
`## Author: HopHopQuest` (or a 0.4.2 walking-map region folder) as HopHopQuest's, and
the ones the new zip lacks are swapped out (`obsolete`). 22 of the 24 folders
above carry `## Author: HopHopQuest`, so 0.1.8 already deletes them; it keeps
`HopHopQuest_Skin_Atlas` and `HopHopQuest_Layout_Atlas` (`## Author: TTik3r`), which
no release shipped (only the 0.4.3 previews). It would also delete
`HopHopQuest_Skin_Example`, and any other author's skin whose TOC gave
`## Author: HopHopQuest`.

## The 0.1.9 work item

- Sweep the 24 folders above by name, whatever their TOC's author line (a test
  in `addons.rs` like the `HopHopQuest_Nav_R` one: a 0.4.2.2 install with them and
  a 0.4.3 preview's Atlas folders, a 0.4.3 zip without them, each gone after
  the update; `HopHopQuest_Skins` installed).
- Never take a `HopHopQuest_Skin_*` or `HopHopQuest_Layout_*` folder for HopHopQuest's
  unless it is one of the ten skins or `HopHopQuest_Layout_Atlas` above: the
  example and other authors' skins stay, whatever their TOC's author line (a
  test with `HopHopQuest_Skin_Example` and `HopHopQuest_Skin_Joes`, both
  `## Author: HopHopQuest`, kept).
