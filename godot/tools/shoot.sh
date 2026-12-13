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
#   --hitch [SECONDS]         also record every frame of a real-time autopilot match
#                             (default 180 s), then 30 s of the first teamfight, into
#                             OUT/hitch.txt: p50/p99/max, hitches (frames of 33,000 us
#                             or more), what the client did in each long frame, and the
#                             machine's load before and after
#   --select-all              shoot hero select once per hero (00_select_<hero>)
#   --no-shots                skip the screenshots
#   --no-smoke                skip the headless smoke match
#   --foreground              run in a normal fullscreen window (default: out of the way)
#
# Windowed runs stay out of the way: launched in the background (macOS `open -g`) into a
# small 480x270 window parked off-screen, unable to take keyboard focus (an override.cfg
# sets display/window/size/no_focus while they run), with App Nap off for that launch only
# (-NSAppSleepDisabled). If Godot activates itself anyway, focus goes straight back to the
# app that was in front. The game still renders, shoots and measures at 1920x1080 inside
# the small window (main.gd scales the content). A watchdog stops a hung run.
#
# The shots are 00_title 00_menu (hero select) 00_loading 01_base 02_lane_clash (~1:10)
# 03_lane_closeup 04_shop 05_scoreboard 06_tower_dive 07_teamfight 08_base_assault
# 09_finale 11_end and 10_midbridge (~1:50, beside the 2D client's
# docs/shots/2d-midbridge.png), at 1920x1080; the front-end and results shots also at
# 1280x720 (<name>_720.png). Logs go next to them.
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
HITCH=0
SHOTS=1
SMOKE=1
FOREGROUND=0
EXTRA=()
while [ $# -gt 0 ]; do
  case "$1" in
    --quality) QUALITY=$2; shift ;;
    --seed) SEED=$2; shift ;;
    --hero) HERO=$2; shift ;;
    --fps) FPS=1 ;;
    --hitch)
      HITCH=180
      case "${2:-}" in [0-9]*) HITCH=$2; shift ;; esac ;;
    --no-shots) SHOTS=0 ;;
    --no-smoke) SMOKE=0 ;;
    --foreground) FOREGROUND=1 ;;
    --select-all) EXTRA+=(--select-all) ;;
    -h|--help) sed -n '2,35p' "$0"; exit 0 ;;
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
PROJECT=$(pwd)

# The .app around the Godot binary (for `open -g`), if there is one.
APP=""
REAL=$(readlink -f "$GODOT" 2>/dev/null || echo "$GODOT")
case "$REAL" in */Contents/MacOS/*) APP=${REAL%/Contents/MacOS/*} ;; esac

# Our runs' command line (also how the watchdog and focus guard find them).
MARK="--path $PROJECT --resolution 480x270"

# Hand focus back to the app that was in front ($1, a bundle id) whenever our Godot takes it.
guard_focus() {
  local prev=$1 mine front
  while sleep 0.4; do
    mine=$(pgrep -f -- "$MARK" | head -1)
    [ -z "$mine" ] && continue
    front=$(lsappinfo info -only pid "$(lsappinfo front)" 2>/dev/null | sed -n 's/.*pid = \([0-9]*\).*/\1/p')
    [ "$front" = "$mine" ] && open -b "$prev" >/dev/null 2>&1
  done
}

trap 'rm -f "$PROJECT/override.cfg"' EXIT

# run_window LOG LIMIT_SECONDS ARGS...: a windowed run, out of the way unless --foreground.
run_window() {
  local log=$1 limit=$2
  shift 2
  if [ "$FOREGROUND" = 1 ]; then
    "$GODOT" --path . -f -- "$@" > "$log" 2>&1
    return
  fi
  printf '[display]\nwindow/size/no_focus=true\n' > "$PROJECT/override.cfg"
  ( trap 'kill $nap 2>/dev/null; exit 0' TERM
    sleep "$limit" & nap=$!
    wait $nap && pkill -f -- "$MARK" ) >/dev/null 2>&1 &
  local dog=$! guard=""
  if [ -n "$APP" ] && [ "$(uname -s)" = Darwin ]; then
    local prev
    prev=$(lsappinfo info -only bundleid "$(lsappinfo front)" 2>/dev/null | sed -n 's/.*"\(.*\)".*/\1/p')
    case "$prev" in
      ""|com.apple.systemuiserver|org.godotengine.godot) ;;
      *) guard_focus "$prev" >/dev/null 2>&1 & guard=$! ;;
    esac
    rm -f "$log"
    open -g -n -W -a "$APP" --stdout "$log" --stderr "$log" \
      --args -NSAppSleepDisabled YES $MARK --position 30000,30000 -- "$@"
  else
    "$GODOT" $MARK --position 30000,30000 -- "$@" > "$log" 2>&1
  fi
  [ -n "$guard" ] && { kill "$guard" 2>/dev/null; wait "$guard" 2>/dev/null; }
  kill "$dog" 2>/dev/null
  wait "$dog" 2>/dev/null
  rm -f "$PROJECT/override.cfg"
}

# Errors the engine or a script printed; the run's own summary lines never contain them.
# Exit-time "RID allocations ... leaked at exit" reports from the renderer shutdown are
# not gameplay errors and are left out.
check_log() {
  local log=$1 what=$2
  if grep -E "^(SCRIPT )?ERROR" "$log" | grep -q -v "leaked at exit"; then
    echo "FAIL $what: errors in $log" >&2
    grep -E -A3 "^(SCRIPT )?ERROR" "$log" | grep -v "leaked at exit" | head -24 >&2
    fail=1
  fi
}

if [ "$SHOTS" = 1 ]; then
  echo "== shoot ($QUALITY, seed $SEED, hero $HERO) -> $OUT"
  run_window "$OUT/shoot.log" 600 --shoot "$OUT" --seed "$SEED" --hero "$HERO" --quality "$QUALITY" \
    ${EXTRA[@]+"${EXTRA[@]}"}
  grep -E "^shot |^shoot done" "$OUT/shoot.log" | sed "s|$OUT/||"
  grep -q "^shoot done" "$OUT/shoot.log" || { echo "FAIL shoot: did not finish, see $OUT/shoot.log" >&2; fail=1; }
  check_log "$OUT/shoot.log" shoot
fi

if [ "$FPS" = 1 ]; then
  echo "== fps ($QUALITY)"
  run_window "$OUT/fps.log" 600 --fps --quality "$QUALITY"
  grep -E "^(FPS|CPU|SYNC|  process)" "$OUT/fps.log"
  grep -q "^FPS midlane" "$OUT/fps.log" || { echo "FAIL fps: no measurement, see $OUT/fps.log" >&2; fail=1; }
  check_log "$OUT/fps.log" fps
fi

if [ "$HITCH" != 0 ]; then
  echo "== hitch ($QUALITY, ${HITCH} s real time; load: $(uptime | sed 's/.*load averages*: //'))"
  run_window "$OUT/hitch.log" $((HITCH + 360)) --hitch "$OUT/hitch.txt" --seconds "$HITCH" \
    --seed "$SEED" --hero "$HERO" --quality "$QUALITY"
  grep -E "^HITCH" "$OUT/hitch.log"
  echo "   load after: $(uptime | sed 's/.*load averages*: //')"
  grep -q "^hitch done" "$OUT/hitch.log" || { echo "FAIL hitch: no recording, see $OUT/hitch.log" >&2; fail=1; }
  check_log "$OUT/hitch.log" hitch
fi

if [ "$SMOKE" = 1 ]; then
  echo "== smoke (headless full match)"
  nice -n 10 "$GODOT" --headless --path . -- --smoke > "$OUT/smoke.log" 2>&1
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
