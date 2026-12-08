# Renaming the project

The project name changes from Polestar to HopHopQuest in every file, folder and identifier. One script does the work, so every chunk is repeatable.

## What the script is

- The command is `node tools/polestar.js rename <plan|apply|check>`.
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
- File names of releases the maintainer already published.
- The maintainer products Polestar Client and Polestar Forge, as the addon name rule already keeps them.
- This fork's own repository slug, until its owner renames it.

To protect one more name, add one entry to `protect` in the map. Add a test line in `tests/rename-tool.test.js`.

## Run order for one chunk

1. Run `rename plan` with the chunk scopes and read the counts.
2. Run `rename apply --phase content` and commit.
3. Run `rename apply --phase moves` and commit.
4. Regenerate derived data, listed below.
5. Run the checks for the chunk and open the pull request.

Two commits keep Git rename detection reliable, because a moved file keeps most of its content.

## Derived data to regenerate

The script cannot edit these by hand. After a run, rebuild each with its owner command.

- Guide manifest hashes, with `forge guide rehash`.
- Golden fixtures under `rust/tests/golden`, including the `.gz` files.
- The binary fixture zip under `apps/client`.
- Generated Lua such as `GuideOrderData.lua`, when its inputs changed.

## Check the result

- `rename check` must print that no unprotected old name is left.
- `rename apply` run a second time must write 0 files and move 0 paths.
- The search `git grep -il polestar` lists only protected names, `legacy/` and skipped files.

## Open pull request branches

When a chunk lands on `next`, a branch made before it still uses the old names. Run `rename apply --root <worktree>` on the branch, commit, then merge `next`.
