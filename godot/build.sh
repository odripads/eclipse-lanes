#!/bin/sh
# Build the GDExtension (Rust sim bridge), copy shared game assets, import the project.
#   sh godot/build.sh            release build (default)
#   sh godot/build.sh debug      faster compile, slower sim
set -eu
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
GODOT=${GODOT:-$(command -v godot || echo /Applications/Godot.app/Contents/MacOS/Godot)}
PROFILE=${1:-release}

if [ "$PROFILE" = "debug" ]; then
  (cd rust && cargo build)
  OUT=rust/target/debug
else
  (cd rust && cargo build --release)
  OUT=rust/target/release
fi

mkdir -p bin
# Copy to a temporary name, then rename over the old library: overwriting a loaded
# dylib in place makes macOS SIGKILL every later process that maps it (a stale
# code-signature cache), and a running game keeps its old copy intact.
install_lib() { cp "$1" "bin/.$2.tmp" && mv -f "bin/.$2.tmp" "bin/$2"; }
case "$(uname -s)" in
  Darwin) install_lib "$OUT/libeclipse_godot.dylib" libeclipse_godot.dylib ;;
  Linux) install_lib "$OUT/libeclipse_godot.so" libeclipse_godot.so ;;
  *) install_lib "$OUT/eclipse_godot.dll" eclipse_godot.dll ;;
esac

# Audio, music, fonts and forge models are shared with the 2D client: copy them in (git-ignored).
mkdir -p assets/game/sfx assets/game/music assets/game/fonts assets/game/heroes
cp ../assets/sfx/*.wav assets/game/sfx/
cp ../assets/music/*.ogg assets/game/music/
cp ../assets/display.ttf assets/game/fonts/cinzel.ttf
cp ../assets/body.ttf assets/game/fonts/manrope.ttf
cp ../assets/heroes/*.png assets/game/heroes/ 2>/dev/null || true
# Painted key art (menu, loading, hero splashes): imported lossless, never VRAM-compressed.
mkdir -p assets/game/art
cp ../assets/art/*.jpg assets/game/art/
# Forge models (tools/forge): every assets/models/<name>.glb replaces its placeholder.
mkdir -p assets/game/models
cp ../assets/models/*.glb ../assets/models/*.json assets/game/models/ 2>/dev/null || true
# Per-hero voice lines: assets/vo/<hero>_<line>.ogg, names in docs/heroes.md. A hero
# without them stays silent.
mkdir -p assets/game/vo
cp ../assets/vo/*.ogg assets/game/vo/ 2>/dev/null || true
# Icons: painted ability sheets, item icon overrides and the baked HUD chrome
# (assets/icons/README.md). icons.gd loads them as images, so Godot doesn't import them.
rm -rf assets/game/icons
mkdir -p assets/game/icons
cp -R ../assets/icons/. assets/game/icons/
find assets/game/icons -name '._*' -type f -delete
touch assets/game/icons/.gdignore

# First run (or new assets): let Godot import everything once, headless.
"$GODOT" --headless --path . --import >/dev/null 2>&1 || "$GODOT" --headless --path . --editor --quit >/dev/null 2>&1 || true
echo "Built. Run:  $GODOT --path $(pwd)"
