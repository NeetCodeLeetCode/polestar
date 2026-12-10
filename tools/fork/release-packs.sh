#!/usr/bin/env bash
# Write the two data packs git does not hold (HopHopQuest_Codex and HopHopQuest_QuestDB) into a folder, taken unchanged
# from the official release zip of the addon's version, then renamed with the rename script.
#
#   tools/fork/release-packs.sh ADDON-DIR OUT-DIR
#
# ADDON-DIR holds the addon folders; its HopHopQuest/HopHopQuest.toc "## Version:" line names the release. The play zip
# (tools/fork/build-zip.sh) and the Codex and data tests (.github/workflows/forge.yml) both take their packs here.
# The script stops with an error when
#   - the release does not exist (for example the addon is newer than the last release),
#   - a data pack is missing from the release zip, or
#   - a data pack's own "## Version:" differs from the addon's.
# Each data pack keeps its LICENSE-DATA.txt. HHQ_RELEASE_ZIP names a local copy of the release zip (no network, tests).
set -euo pipefail

ADDON="${1:?usage: release-packs.sh ADDON-DIR OUT-DIR}"
OUT="${2:?usage: release-packs.sh ADDON-DIR OUT-DIR}"
REPO_URL="${HOPHOPQUEST_RELEASE_REPO:-https://github.com/fitzforge/polestar}"
# The maintainer's release zip holds its packs under the maintainer's names, so these stay on purpose (rename:keep-start)
PACKS=(Polestar_Codex Polestar_QuestDB)
RELEASE_NAME=Polestar
# rename:keep-end
RELEASE_ZIP="${HHQ_RELEASE_ZIP:-}"
TOOLS_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

die() { echo "release-packs: $*" >&2; exit 1; }
version_of() { sed -n 's/^## Version:[[:space:]]*\([^[:space:]]*\).*/\1/p' "$1" | head -n 1; }

VERSION="$(version_of "$ADDON/HopHopQuest/HopHopQuest.toc")"
[ -n "$VERSION" ] || die "no '## Version:' line in $ADDON/HopHopQuest/HopHopQuest.toc"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

# 1. The official release zip of that version.
URL="$REPO_URL/releases/download/v$VERSION/$RELEASE_NAME-$VERSION.zip"
if [ -n "$RELEASE_ZIP" ]; then
	echo "release-packs: addon version $VERSION; using $RELEASE_ZIP"
	cp "$RELEASE_ZIP" "$WORK/release.zip"
else
	echo "release-packs: addon version $VERSION; fetching $URL"
	curl -fsSL --retry 3 -o "$WORK/release.zip" "$URL" \
		|| die "no release zip for version $VERSION ($URL). The addon is probably newer than the last official release, so no matching data packs exist."
fi
mkdir "$WORK/release" "$WORK/packs"
unzip -q "$WORK/release.zip" -d "$WORK/release"

# 2. Check each pack against the addon's version.
for pack in "${PACKS[@]}"; do
	[ -f "$WORK/release/$pack/$pack.toc" ] || die "$pack is not in the release zip for $VERSION"
	PACK_VERSION="$(version_of "$WORK/release/$pack/$pack.toc")"
	[ "$PACK_VERSION" = "$VERSION" ] || die "$pack is version '$PACK_VERSION' but the addon is '$VERSION'"
	[ -f "$WORK/release/$pack/LICENSE-DATA.txt" ] || die "$pack has no LICENSE-DATA.txt in the release zip"
	cp -r "$WORK/release/$pack" "$WORK/packs/$pack"
done

# 3. Rename the packs with the same script as the addon, so the folder, the TOC and every name inside agree.
node "$TOOLS_DIR/hophopquest.js" rename apply --root "$WORK/packs" > /dev/null || die "the rename of the data packs failed"
node "$TOOLS_DIR/hophopquest.js" rename check --root "$WORK/packs" > /dev/null || die "a data pack still holds the maintainer's name"

mkdir -p "$OUT"
for dir in "$WORK/packs"/*/; do
	rm -rf "$OUT/$(basename "$dir")"
	cp -r "$dir" "$OUT/$(basename "$dir")"
done
echo "release-packs: wrote $(cd "$WORK/packs" && echo *) to $OUT from release v$VERSION"
