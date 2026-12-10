#!/usr/bin/env bash
# Build one play zip that installs on its own: the addon folders from git, plus the two data packs git does not
# hold (HopHopQuest_Codex and HopHopQuest_QuestDB), taken unchanged from the official release zip of the same version.
#
#   tools/fork/build-zip.sh [git-ref] [output-dir]
#
# The release is the "## Version:" line of addon/HopHopQuest/HopHopQuest.toc at the ref; tools/fork/release-packs.sh
# fetches and checks the packs and stops with an error when they do not match. Each data pack keeps its LICENSE-DATA.txt,
# so the notices that ship with the release ship with this zip too.
set -euo pipefail

REF="${1:-HEAD}"
OUT="${2:-/mnt/project-files/hophopquest-combined-build}"
TOOLS_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

die() { echo "build-zip: $*" >&2; exit 1; }
version_of() { sed -n 's/^## Version:[[:space:]]*\([^[:space:]]*\).*/\1/p' "$1" | head -n 1; }

cd "$(git rev-parse --show-toplevel)"
HASH="$(git rev-parse --short "$REF")"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

# 1. The addon folders from git, the same recipe as before.
mkdir "$WORK/tree"
git archive "$REF:addon" | tar -x -C "$WORK/tree"
rm -rf "$WORK/tree/HopHopQuest_Skin_Example" "$WORK/tree/README.md"
VERSION="$(version_of "$WORK/tree/HopHopQuest/HopHopQuest.toc")"
[ -n "$VERSION" ] || die "no '## Version:' line in HopHopQuest.toc at $REF"
sed -i "s/^## X-Build: dev\$/## X-Build: $HASH/" "$WORK/tree/HopHopQuest/HopHopQuest.toc"

# 2. The data packs from the official release zip of that version, renamed (tools/fork/release-packs.sh).
"$TOOLS_DIR/fork/release-packs.sh" "$WORK/tree" "$WORK/tree"

# 3. Zip it.
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)" # the zip step below runs in another folder, so a relative output folder must become absolute
ZIP="$OUT/HopHopQuest-AddOns-next-$HASH.zip"
rm -f "$ZIP"
(cd "$WORK/tree" && zip -qr "$ZIP" .)
echo "build-zip: wrote $ZIP ($(du -h "$ZIP" | cut -f1)), with the data packs of release v$VERSION"
