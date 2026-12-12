#!/usr/bin/env bash
# Screenshots of a scripted autopilot match, then a headless smoke match played to a winner.
#
#   sh godot/tools/shoot.sh                  PNGs into godot/shots/latest, then the smoke run
#   sh godot/tools/shoot.sh OUT_DIR          PNGs into OUT_DIR
#
# Options (anywhere on the line):
#   --quality high|balanced   render preset for the shots (default balanced, the 60 fps one)
#   --seed N                  match seed (default 7)
#   --hero N                  hero the autopilot plays (default 0)
#   --fps                     also measure fps in the midlane fight and in a teamfight
#   --no-shots                skip the screenshots
#   --no-smoke                skip the headless smoke match
#   --windowed                shoot in a window (macOS clamps a 1080p window to the screen)
#
# The shots are 00_menu 01_base 02_lane_clash (~1:10) 03_lane_closeup 04_shop
# 05_scoreboard 06_tower_dive 07_teamfight 08_base_assault 09_end, at 1920x1080 when
# fullscreen on a 1080p display. Logs go next to them.
#
# Exits non-zero if any run prints a script or engine error, if the shoot does not finish,
# or if the smoke match does not reach a winner.
set -uo pipefail
cd "$(dirname "$0")/.."
GODOT=${GODOT:-$(command -v godot || echo /Applications/Godot.app/Contents/MacOS/Godot)}

OUT=shots/latest
QUALITY=balanced
SEED=7
HERO=0
FPS=0
SHOTS=1
SMOKE=1
SCREEN=-f
while [ $# -gt 0 ]; do
  case "$1" in
    --quality) QUALITY=$2; shift ;;
    --seed) SEED=$2; shift ;;
    --hero) HERO=$2; shift ;;
    --fps) FPS=1 ;;
    --no-shots) SHOTS=0 ;;
    --no-smoke) SMOKE=0 ;;
    --windowed) SCREEN= ;;
    -h|--help) sed -n '2,22p' "$0"; exit 0 ;;
    *) OUT=$1 ;;
  esac
  shift
done

lib=bin/libeclipse_godot.dylib
[ "$(uname -s)" = Linux ] && lib=bin/libeclipse_godot.so
if [ ! -f "$lib" ]; then
  echo "No GDExtension in godot/bin: run  sh godot/build.sh  first." >&2
  exit 2
fi

mkdir -p "$OUT"
OUT=$(cd "$OUT" && pwd)
fail=0

# Errors the engine or a script printed; the run's own summary lines never contain them.
check_log() {
  local log=$1 what=$2
  if grep -q -E "^(SCRIPT )?ERROR" "$log"; then
    echo "FAIL $what: errors in $log" >&2
    grep -E -A3 "^(SCRIPT )?ERROR" "$log" | head -24 >&2
    fail=1
  fi
}

if [ "$SHOTS" = 1 ]; then
  echo "== shoot ($QUALITY, seed $SEED, hero $HERO) -> $OUT"
  "$GODOT" --path . $SCREEN -- --shoot "$OUT" --seed "$SEED" --hero "$HERO" --quality "$QUALITY" \
    > "$OUT/shoot.log" 2>&1
  grep -E "^shot |^shoot done" "$OUT/shoot.log" | sed "s|$OUT/||"
  grep -q "^shoot done" "$OUT/shoot.log" || { echo "FAIL shoot: did not finish, see $OUT/shoot.log" >&2; fail=1; }
  check_log "$OUT/shoot.log" shoot
fi

if [ "$FPS" = 1 ]; then
  echo "== fps ($QUALITY)"
  "$GODOT" --path . $SCREEN -- --fps --quality "$QUALITY" > "$OUT/fps.log" 2>&1
  grep -E "^(FPS|CPU|SYNC|  process)" "$OUT/fps.log"
  grep -q "^FPS midlane" "$OUT/fps.log" || { echo "FAIL fps: no measurement, see $OUT/fps.log" >&2; fail=1; }
  check_log "$OUT/fps.log" fps
fi

if [ "$SMOKE" = 1 ]; then
  echo "== smoke (headless full match)"
  "$GODOT" --headless --path . -- --smoke > "$OUT/smoke.log" 2>&1
  code=$?
  grep "^SMOKE" "$OUT/smoke.log"
  if [ $code -ne 0 ] || ! grep -q "^SMOKE OK" "$OUT/smoke.log"; then
    echo "FAIL smoke: exit $code, see $OUT/smoke.log" >&2
    fail=1
  fi
  check_log "$OUT/smoke.log" smoke
fi

[ $fail = 0 ] && echo "OK  $OUT"
exit $fail
