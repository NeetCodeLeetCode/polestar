#!/usr/bin/env bash
# Build one play zip that installs on its own: the addon folders from git, plus the two data packs git does not
# hold (HopHopQuest_Codex and HopHopQuest_QuestDB), taken unchanged from the official release zip of the same version.
#
#   [HHQ_BUILD_NUMBER=<n>] tools/fork/build-zip.sh [git-ref] [output-dir]
#
# The build number <n> counts up with each play zip (HopHopQuest-<n>-<hash>.zip). It goes into the TOC as
# "## X-Build-Number:", and the addon compares it to tell which build is newer (Core/Update.lua): a zip built without
# it says "dev" there, hears no update notice and sends none, and keeps the name HopHopQuest-AddOns-next-<hash>.zip.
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
# The GPL text and the additional permissions go into the addon folder, as the official release zip does with LICENSE.
for licence in LICENSE LICENSE-EXCEPTION.md; do
	git show "$REF:$licence" > "$WORK/tree/HopHopQuest/$licence" || die "no $licence at $REF"
done
# The credits page lists nobody of the exclude list (data/credits.json): an upstream merge can bring a name back.
git show "$REF:data/credits.json" > "$WORK/credits.json" || die "no data/credits.json at $REF"
node "$TOOLS_DIR/fork/credits-exclude.js" "$WORK/tree/HopHopQuest/Core/Credits.lua" "$WORK/credits.json" || die "the credits page lists an excluded name at $REF"
VERSION="$(version_of "$WORK/tree/HopHopQuest/HopHopQuest.toc")"
[ -n "$VERSION" ] || die "no '## Version:' line in HopHopQuest.toc at $REF"
sed -i "s/^## X-Build: dev\$/## X-Build: $HASH/" "$WORK/tree/HopHopQuest/HopHopQuest.toc"
NUMBER="${HHQ_BUILD_NUMBER:-}"
if [ -n "$NUMBER" ]; then
	[[ "$NUMBER" =~ ^[1-9][0-9]{0,5}$ ]] || die "HHQ_BUILD_NUMBER must be a whole number from 1 to 999999, not '$NUMBER'"
	sed -i "s/^## X-Build-Number: dev\$/## X-Build-Number: $NUMBER/" "$WORK/tree/HopHopQuest/HopHopQuest.toc"
	grep -q "^## X-Build-Number: $NUMBER\$" "$WORK/tree/HopHopQuest/HopHopQuest.toc" || die "the TOC has no '## X-Build-Number: dev' line to stamp"
fi

# 2. The data packs from the official release zip of that version, renamed (tools/fork/release-packs.sh).
"$TOOLS_DIR/fork/release-packs.sh" "$WORK/tree" "$WORK/tree"

# 3. Zip it.
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)" # the zip step below runs in another folder, so a relative output folder must become absolute
if [ -n "$NUMBER" ]; then ZIP="$OUT/HopHopQuest-$NUMBER-$HASH.zip"; else ZIP="$OUT/HopHopQuest-AddOns-next-$HASH.zip"; fi
rm -f "$ZIP"
(cd "$WORK/tree" && zip -qr "$ZIP" .)
echo "build-zip: wrote $ZIP ($(du -h "$ZIP" | cut -f1)), with the data packs of release v$VERSION"
