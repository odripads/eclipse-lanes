#!/bin/sh
# Package the current commit for playing online with a friend: Eclipse-macOS.zip (Apple
# Silicon app) and Eclipse-Windows.zip (Eclipse.exe, Eclipse.pck and eclipse_godot.dll),
# both from HEAD, so the two builds share one sim and one build id (the lobby refuses a
# friend whose build differs).
#
#   sh godot/tools/package_friend_build.sh [--keep]
#
# Works on a copy of HEAD (git archive) under $ECLIPSE_STAGE, never on the checkout:
# commit first. Needs the Godot 4.8 export templates (macOS and Windows), the Rust
# Windows target and mingw-w64:
#   rustup target add x86_64-pc-windows-gnu && brew install mingw-w64
# Big outputs stay off the internal disk: the stage, the cargo targets and the zips
# default to the SSD below; set ECLIPSE_STAGE, ECLIPSE_CARGO_TARGET and ECLIPSE_BUILDS
# to put them elsewhere. --keep leaves the stage (and its imported assets) for the next run.
set -eu
REPO=$(cd "$(dirname "$0")/../.." && pwd)
export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:$PATH"
SSD=/Volumes/SSDODRI25
STAGE=${ECLIPSE_STAGE:-$SSD/eclipse-builds/stage}
TARGET=${ECLIPSE_CARGO_TARGET:-$SSD/eclipse-builds/cargo-target}
OUT=${ECLIPSE_BUILDS:-$SSD/eclipse-builds}
case "$STAGE$TARGET$OUT" in
  *"$SSD"*) [ -d "$SSD" ] || {
    echo "$SSD isn't mounted: plug the SSD in, or set ECLIPSE_STAGE, ECLIPSE_CARGO_TARGET and ECLIPSE_BUILDS"
    exit 1
  } ;;
esac
GODOT=${GODOT:-$(command -v godot || echo /Applications/Godot.app/Contents/MacOS/Godot)}
KEEP=0
[ "${1:-}" = "--keep" ] && KEEP=1
export CARGO_TARGET_DIR="$TARGET"
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-2}
mkdir -p "$OUT" "$TARGET" "$OUT/tmp"
export TMPDIR="$OUT/tmp"

cd "$REPO"
REV=$(git rev-parse --short HEAD)
if [ -n "$(git status --porcelain --untracked-files=no)" ]; then
  echo "note: the checkout has uncommitted changes; packaging HEAD ($REV) without them"
fi
echo "== staging $REV in $STAGE"
rm -rf "$STAGE/src"
mkdir -p "$STAGE/src"
git archive HEAD | tar -x -C "$STAGE/src"
SRC="$STAGE/src"

echo "== macOS library, assets and import (godot/build.sh)"
(cd "$SRC" && GODOT="$GODOT" sh godot/build.sh)

echo "== Windows library (x86_64-pc-windows-gnu)"
(cd "$SRC/godot/rust" && cargo build --release --target x86_64-pc-windows-gnu)
cp "$TARGET/x86_64-pc-windows-gnu/release/eclipse_godot.dll" "$SRC/godot/bin/eclipse_godot.dll"

# The painted icons are read as plain images (icons.gd), so Godot doesn't import them in
# the checkout (.gdignore). An export only carries files Godot knows, so here they are
# marked "keep": exported byte for byte, still read with Image.load_from_file.
ICONS="$SRC/godot/assets/game/icons"
rm -f "$ICONS/.gdignore"
find "$ICONS" -type f -name '*.png' | while read -r f; do
  printf '[remap]\n\nimporter="keep"\n' >"$f.import"
done
find "$SRC" -name '._*' -type f -delete 2>/dev/null || true
"$GODOT" --headless --path "$SRC/godot" --import >/dev/null 2>&1 || true

BUILD_ID=$(cd "$SRC/godot" && "$GODOT" --headless --path . -s tools/build_id.gd 2>/dev/null | sed -n 's/^BUILD_ID //p' | head -n 1)
echo "== build id ${BUILD_ID:-unknown}"

PACK="$STAGE/pack"
rm -rf "$PACK"
mkdir -p "$PACK/Eclipse-Windows"
README="$PACK/README-online.txt"
{
  echo "Eclipse: The Sundered Vale, build $REV (online build id ${BUILD_ID:-unknown})"
  echo "Both players need this same build: the lobby turns away a different one."
  echo "How to play online together: see online.md (Tailscale, hosting, joining)."
} >"$README"

echo "== exporting macOS"
"$GODOT" --headless --path "$SRC/godot" --export-release "macOS" "$PACK/Eclipse-macOS.zip"
echo "== exporting Windows"
"$GODOT" --headless --path "$SRC/godot" --export-release "Windows Desktop" "$PACK/Eclipse-Windows/Eclipse.exe"
for f in Eclipse.exe Eclipse.pck eclipse_godot.dll; do
  [ -f "$PACK/Eclipse-Windows/$f" ] || { echo "missing $f in the Windows export"; exit 1; }
done
[ -f "$PACK/Eclipse-macOS.zip" ] || { echo "missing the macOS export"; exit 1; }
cp "$README" "$SRC/docs/online.md" "$PACK/Eclipse-Windows/"
(cd "$PACK" && zip -q -j Eclipse-macOS.zip README-online.txt "$SRC/docs/online.md")
(cd "$PACK" && rm -f Eclipse-Windows.zip && zip -q -r Eclipse-Windows.zip Eclipse-Windows)
find "$PACK" -name '._*' -type f -delete 2>/dev/null || true

mv -f "$PACK/Eclipse-macOS.zip" "$OUT/Eclipse-macOS.zip"
mv -f "$PACK/Eclipse-Windows.zip" "$OUT/Eclipse-Windows.zip"
echo "$REV ${BUILD_ID:-unknown}" >"$OUT/BUILD.txt"
[ "$KEEP" = 1 ] || rm -rf "$STAGE"
find "$OUT" -maxdepth 1 -name '._*' -type f -delete 2>/dev/null || true
ls -lh "$OUT/Eclipse-macOS.zip" "$OUT/Eclipse-Windows.zip"
echo "Packaged $REV: send Eclipse-Windows.zip to your friend; keep Eclipse-macOS.zip yourself."
