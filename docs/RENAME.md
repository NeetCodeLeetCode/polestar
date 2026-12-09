# Renaming the project

The project name changes from Polestar to HopHopQuest in every file, folder and identifier. One script does the work, so every chunk is repeatable.

## What the script is

- The command is `node tools/hophopquest.js rename <plan|apply|check>`.
- `node tools/rename/run.js <verb>` runs the same command alone. Use it for a chunk, because the full CLI cannot load between the content run and the moves run.
- The rules are data in `tools/rename/map.json`. The code in `tools/lib/rename/` holds no names.
- The script skips its own files, `legacy/` and this page, because they must keep the old name.

## The three verbs

1. `plan` is a dry run. It prints counts, protected hits, path moves and collisions. It writes nothing.
2. `apply` writes the change. Content changes come first at the old paths, then the moves.
3. `check` exits with 1 while an unprotected old name is left. The strict gate runs it.

Add `--root <dir>` to run on another tree, such as a pull request branch or an unpacked pack. Add `--json` for data output.

## Scopes

Each occurrence has one kind. A scope picks kinds, so a chunk changes only what it owns.

- `outer` is the name joined to other word parts or to a file extension. Examples are folders, saved variables, binding names and TOC keys.
- `namespace` is the bare name used as a code table, such as the global in Lua.
- `prose` is the bare name anywhere else, such as comments and text.
- `paths` renames files and folders.

Run `rename plan --scope outer,paths` to see one chunk before it is applied.

## Protected names

A protected name keeps the old spelling because it points outside the fork. The map lists each one with its reason.

- The maintainer repository, web site, Discord invite and CurseForge page.
- The runner labels set on the maintainer machines.
- The maintainer's desktop client, `apps/client`: its signed fixtures, pinned key ids, pack folder prefix and crate name belong to the maintainer's pack site. The script skips the folder, and the name `polestar-client` stays in workflows and docs.
- File names of releases the maintainer already published (`Polestar-<version>.zip`, `Polestar.Client_*`). The pack zips this fork builds are named `HopHopQuestPack_<id>-<version>.zip`.
- The maintainer products Polestar Client and Polestar Forge, as the addon name rule already keeps them.
- This fork's own repository slug, until its owner renames it.

To protect one more name, add one entry to `protect` in the map. Add a test line in `tests/rename-tool.test.js`.

## Run order for one chunk

1. Run `rename plan` with the chunk scopes and read the counts.
2. Run `node tools/rename/run.js apply --phase content` and commit.
3. Run `node tools/rename/run.js apply --phase moves` and commit.
4. Regenerate derived data, listed below.
5. Run the checks for the chunk and open the pull request.

Two commits keep Git rename detection reliable, because a moved file keeps most of its content.

## Derived data to regenerate

The script cannot edit these by hand. After a run, rebuild each with its owner command.

- Guide manifest hashes (`guides/GENERATED.json`, `forge/seed/SEED.json`) and the nav pack hashes (`PACK.json`, its loaders and `Nav.xml`). Recompute each with the rule of its checker.
- Golden fixtures under `rust/tests/golden`, including the `.gz` files: run the owning test with `FORGE_GOLDEN_BLESS=1`, then read the diff. Only sizes, hashes and sort order may change.
- Input hashes in `tests/fixtures/names/expected/*/LICENSE-DATA.txt`.
- Generated Lua such as `GuideOrderData.lua`, when its inputs changed.
- Rust format: the new name is longer, so run `cargo fmt` on the files the CI format check names.

The longer name also breaks code that bakes in the old length (a slice of 8 bytes, an underline of `=` signs, a 64 character folder cut) and tests that expect the old sort order of file names.
Search the diff for both after each run. `forge-guide/src/manifest.rs` `is_our_folder` was one.

## Check the result

- `rename check` must print that no unprotected old name is left.
- `rename apply` run a second time must write 0 files and move 0 paths.
- The search `git grep -il polestar` lists only protected names, `legacy/` and skipped files.

## Keep markers

A line that holds `rename:keep` keeps its names. Every line between `rename:keep-start` and `rename:keep-end` keeps its names too.
Use a marker only for a name that belongs to another project, such as the names inside the maintainer's release zip.

## Open pull request branches

When a chunk lands on `next`, a branch made before it still uses the old names. Port its changes as a patch.

1. Run `git diff <base> <branch> > feature.patch`, where `<base>` is the commit the branch started from.
2. Run `node tools/hophopquest.js rename patch feature.patch --out ported.patch`.
3. On a new branch from `next`, run `git apply ported.patch`.

The command renames paths and text in each file section. It leaves a section for a skipped file as it is.

## Merging the maintainer's later changes

A plain merge of the maintainer's branch collides on every renamed path. Use a mirror branch instead.
The mirror holds each maintainer tree with the rename applied, so a merge carries only the new maintainer changes.

First time, once the rename is on `next`:

1. Find the maintainer commit that `next` already contains. Call it `<last>`.
2. Run `node tools/hophopquest.js rename mirror --branch upstream-renamed --ref <last> --init`.
3. On `next`, with a clean work tree, run `node tools/hophopquest.js rename link --branch upstream-renamed`. This merge changes no file.

Every later sync:

1. Fetch the maintainer commit. Call it `<new>`.
2. Run `node tools/hophopquest.js rename mirror --branch upstream-renamed --ref <new>`. Use `--tree <folder>` for an unpacked archive.
3. On `next`, run `git merge upstream-renamed`. Our changes win a collision, per the standing rule.

The mirror commands never touch the checkout. They build the commit from a temporary folder and a temporary index.
If Git warns that rename detection was skipped, run the merge once with `git -c merge.renameLimit=5000 merge upstream-renamed`.
The test `tests/rename-mirror.test.js` proves the sequence on a small repository.

## The play zip

`tools/fork/build-zip.sh` adds the maintainer's two data packs from the official release zip. Those packs keep the maintainer's names there.
When the addon folders carry the new name, the script runs `rename apply` and `rename check` on the packs before it zips them.
Set `HHQ_RELEASE_ZIP=<file>` to use a local copy of the release zip.

## Player data

The client keeps saved variables in files named after the addon folder.
A renamed folder starts with empty settings, so five stub folders keep the old names.

| Folder in `legacy/addons` | Old saved variables it keeps |
| --- | --- |
| `Polestar` | `PolestarDB`, `PolestarLanguage`, `PolestarFlightsDB`, `PolestarCharDB` |
| `Polestar_Recorder` | `PolestarRecorderDB`, `PolestarRecorderCharDB` |
| `Polestar_Diagnostics` | `PolestarDiagnosticsDB` |
| `Polestar_SessionLog` | `PolestarSessionLogDB` |
| `Polestar_Arcade` | `Polestar_ArcadeDB`, `Polestar_TetrisDB` |

Each stub is load-on-demand and holds a TOC only. The `Polestar` stub also holds the old key bind names.
`Core/OldName.lua` loads the stubs while the addon's files load, never inside `ADDON_LOADED`.

Rules, each pinned by `tests/rename-old-name.test.js` and `tests/addontest/old-name.rs`:

0. When nothing moves, or a move fails, the variable stays nil. The account then starts fresh and setup opens, as for a new player. No player has to back anything up.
1. A new saved variable adopts the old one only when it is nil, or when it is the table a file made while loading. A new table, even an empty one, always wins.
2. The adopted copy has every string key and value converted with the rename's case map. Names that point at the maintainer's project stay.
3. Logs (Recorder, Diagnostics, SessionLog, Arcade) keep their text as it is.
4. The old table is not changed. A stub keeps it as a way back.
5. Key binds move once per character with `GetBindingKey`, `SetBinding` and `SaveBindings`. A flag in the character's saved table records it.
   The stubs `Polestar` and `Polestar_Recorder` keep a `Bindings.xml`, because the old folders had one. The client caches that file and warns when it is gone.
6. TOC keys read through `HopHopQuest.OldName.Meta`. A skin or pack with `X-Polestar-Skin` keeps working.
7. The global `Polestar` is the same table as `HopHopQuest`, for add-ons written against it.

Not checked without the game: that the stub's saved variables are in place when `LoadAddOn` returns, that the client keeps old binding names it can no longer see, and how the client treats a dependency on a load-on-demand addon.
The in-game matrix in the release note covers those three.

### Install note for players

1. Close the game.
2. Open the `Interface\AddOns` folder. Do not touch the `WTF` folder.
3. Delete every folder whose name starts with `Polestar`. In PowerShell: `Remove-Item -Recurse -Force .\Polestar*`
4. Unzip the new zip into `Interface\AddOns`. It holds the `HopHopQuest` folders and the five stub folders.
5. Start the game again. A `/reload` does not load new folders.
6. Log in each character once. The addon moves its settings and key binds at the first login.
7. Delete the five `Polestar` stub folders only after every character has logged in once.
