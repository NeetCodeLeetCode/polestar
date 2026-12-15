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
3. `check` exits with 1 while an unprotected old name is left. The strict gate, `tests/rename-strict.test.js`, runs it on every test run.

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
- The search `git grep -il polestar` lists only protected names and skipped files.
- When `tests/rename-strict.test.js` fails, write the new name in the line it names. For a name that must stay, add a protect pattern to the map or a keep marker.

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

The script checks the release zip against `tools/fork/release-packs.sha256`. After a sync that raises the addon version, check the new zip against the official release page and add its line: `sha256sum Polestar-<version>.zip`. The script prints the hash it found when the line is missing.
When the addon folders carry the new name, the script runs `rename apply` and `rename check` on the packs before it zips them.
Set `HHQ_RELEASE_ZIP=<file>` to use a local copy of the release zip.

## Player data

The client keeps saved variables in files named after the addon folder.
The renamed addon therefore starts with empty settings, as a fresh install, and setup opens. Nothing moves from the old files.
The decision is the owner's: re-running setup costs a player less than any carry-over that cannot be tested without the game.

What still answers to the old name, in `Core/OldName.lua`:

1. TOC keys read through `HopHopQuest.OldName.Meta`. A skin or pack with `X-Polestar-Skin` keeps working.
2. The global `Polestar` is the same table as `HopHopQuest`, for add-ons written against it.

3. A first-party folder with the old name that is still installed beside the new one is switched off for the next load, and one chat line names it: delete the folders, then type `/reload`. A skin or pack by someone else under the old name has no new-name twin and is left alone. `OldName.Guard` does this at login.

The zip holds no folder that starts with the old name. The old WTF files stay where they are and nothing reads them.
Tests: `tests/rename-old-name.test.js` and `tests/addontest/old-name.rs`.

### Update through the CurseForge app

The app saves the folder names of each installed file. On an update it removes the folders of the old file and then unpacks the new file, so the old `Polestar` folders leave and the `HopHopQuest` folders arrive (reported for app 1.326 by an addon author; not tested here with this project). A player who unpacked a zip by hand keeps the old folders. `OldName.Guard` covers that case.
The old saved settings stay in `WTF` and nothing reads them. Every player starts as on a fresh install and setup opens at the first login.

### Install note for players

1. Close the game.
2. Open the `Interface\AddOns` folder. Do not touch the `WTF` folder.
3. Delete every folder whose name starts with `Polestar`. In PowerShell: `Remove-Item -Recurse -Force .\Polestar*`
4. Unzip the new zip into `Interface\AddOns`.
5. Start the game again. A `/reload` does not load new folders.
6. Run setup at the first login. Settings and key binds start fresh.
