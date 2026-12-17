#!/bin/sh
# Run Godot on this project in a small off-screen window that never takes focus:
#   sh godot/tools/offscreen.sh -s tools/lineup.gd -- OUT.png --view game
set -eu
cd "$(dirname "$0")/.."
GODOT=${GODOT:-$(command -v godot || echo /Applications/Godot.app/Contents/MacOS/Godot)}
trap 'rm -f override.cfg' EXIT INT TERM
printf '[display]\nwindow/size/no_focus=true\n' > override.cfg
"$GODOT" --path "$PWD" --resolution 320x180 --position 30000,30000 "$@"
