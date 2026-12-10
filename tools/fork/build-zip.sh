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
# The release zip is HopHopQuest-<version>.zip on https://github.com/fitzforge/polestar/releases, where <version> is
# the "## Version:" line of addon/HopHopQuest/HopHopQuest.toc at the ref. The script stops with an error when
#   - the release does not exist (for example the ref is newer than the last release),
#   - a data pack is missing from the release zip, or
#   - a data pack's own "## Version:" differs from the addon's.
# Each data pack keeps its LICENSE-DATA.txt, so the notices that ship with the release ship with this zip too.
set -euo pipefail

REF="${1:-HEAD}"
OUT="${2:-/mnt/project-files/hophopquest-combined-build}"
REPO_URL="${HOPHOPQUEST_RELEASE_REPO:-https://github.com/fitzforge/polestar}"
# The maintainer's release zip holds its packs under the maintainer's names, so these stay on purpose (rename:keep-start)
PACKS=(Polestar_Codex Polestar_QuestDB)
RELEASE_NAME=Polestar
# rename:keep-end
# A local copy of the release zip, for a build with no network and for tests.
RELEASE_ZIP="${HHQ_RELEASE_ZIP:-}"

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
NUMBER="${HHQ_BUILD_NUMBER:-}"
if [ -n "$NUMBER" ]; then
	[[ "$NUMBER" =~ ^[1-9][0-9]{0,5}$ ]] || die "HHQ_BUILD_NUMBER must be a whole number from 1 to 999999, not '$NUMBER'"
	sed -i "s/^## X-Build-Number: dev\$/## X-Build-Number: $NUMBER/" "$WORK/tree/HopHopQuest/HopHopQuest.toc"
	grep -q "^## X-Build-Number: $NUMBER\$" "$WORK/tree/HopHopQuest/HopHopQuest.toc" || die "the TOC has no '## X-Build-Number: dev' line to stamp"
fi

# 2. The official release zip of that version.
URL="$REPO_URL/releases/download/v$VERSION/$RELEASE_NAME-$VERSION.zip"
if [ -n "$RELEASE_ZIP" ]; then
	echo "build-zip: addon version $VERSION at $HASH; using $RELEASE_ZIP"
	cp "$RELEASE_ZIP" "$WORK/release.zip"
else
	echo "build-zip: addon version $VERSION at $HASH; fetching $URL"
	curl -fsSL --retry 3 -o "$WORK/release.zip" "$URL" \
		|| die "no release zip for version $VERSION ($URL). The ref is probably newer than the last official release, so no matching data packs exist."
fi
mkdir "$WORK/release"
unzip -q "$WORK/release.zip" -d "$WORK/release"

# 3. Check each pack against the addon's version, then add it.
for pack in "${PACKS[@]}"; do
	[ -f "$WORK/release/$pack/$pack.toc" ] || die "$pack is not in the release zip for $VERSION"
	PACK_VERSION="$(version_of "$WORK/release/$pack/$pack.toc")"
	[ "$PACK_VERSION" = "$VERSION" ] || die "$pack is version '$PACK_VERSION' but the addon is '$VERSION'"
	[ -f "$WORK/release/$pack/LICENSE-DATA.txt" ] || die "$pack has no LICENSE-DATA.txt in the release zip"
	rm -rf "$WORK/tree/$pack"
	mkdir -p "$WORK/packs"
	cp -r "$WORK/release/$pack" "$WORK/packs/$pack"
done

# The packs use the maintainer's names. When the addon folders carry the new name, rename the packs with the same script,
# so the folder, the TOC and every name inside agree with the addon.
if [ -d "$WORK/tree/HopHopQuest" ]; then
	node "$TOOLS_DIR/hophopquest.js" rename apply --root "$WORK/packs" > /dev/null || die "the rename of the data packs failed"
	node "$TOOLS_DIR/hophopquest.js" rename check --root "$WORK/packs" > /dev/null || die "a data pack still holds the maintainer's name"
fi
for dir in "$WORK/packs"/*/; do
	cp -r "$dir" "$WORK/tree/$(basename "$dir")"
done

# 4. Zip it.
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)" # the zip step below runs in another folder, so a relative output folder must become absolute
if [ -n "$NUMBER" ]; then ZIP="$OUT/HopHopQuest-$NUMBER-$HASH.zip"; else ZIP="$OUT/HopHopQuest-AddOns-next-$HASH.zip"; fi
rm -f "$ZIP"
(cd "$WORK/tree" && zip -qr "$ZIP" .)
echo "build-zip: wrote $ZIP ($(du -h "$ZIP" | cut -f1)), with ${PACKS[*]} from release v$VERSION"
