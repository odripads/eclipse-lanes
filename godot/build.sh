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
case "$(uname -s)" in
  Darwin) cp "$OUT/libeclipse_godot.dylib" bin/ ;;
  Linux) cp "$OUT/libeclipse_godot.so" bin/ ;;
  *) cp "$OUT/eclipse_godot.dll" bin/ ;;
esac

# Audio, music, fonts and forge models are shared with the 2D client: copy them in (git-ignored).
mkdir -p assets/game/sfx assets/game/music assets/game/fonts assets/game/heroes
cp ../assets/sfx/*.wav assets/game/sfx/
cp ../assets/music/*.ogg assets/game/music/
cp ../assets/display.ttf assets/game/fonts/cinzel.ttf
cp ../assets/body.ttf assets/game/fonts/manrope.ttf
cp ../assets/heroes/*.png assets/game/heroes/ 2>/dev/null || true
# Forge models (tools/forge): every assets/models/<name>.glb replaces its placeholder.
mkdir -p assets/game/models
cp ../assets/models/*.glb ../assets/models/*.json assets/game/models/ 2>/dev/null || true

# First run (or new assets): let Godot import everything once, headless.
"$GODOT" --headless --path . --import >/dev/null 2>&1 || "$GODOT" --headless --path . --editor --quit >/dev/null 2>&1 || true
echo "Built. Run:  $GODOT --path $(pwd)"
