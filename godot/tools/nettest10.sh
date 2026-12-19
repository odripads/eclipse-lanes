#!/bin/sh
# The ten-player online test: the host and one full client (headless Eclipse, the whole
# game: net_test.gd) and eight light players (netpeers.gd: the real network session and
# sim, nothing drawn), each on its own simulated home line from 8 to 90 ms one way with
# jitter and loss. During the match one player freezes for 1.5 s every 25 s, one crashes
# and rejoins, three drop in the same moment and rejoin together, one quits, and
# one's own sim goes wrong (the host drops that one alone); one is dead silent for 12 s
# while it loads, and the full client loses its line and rejoins. Then
# everyone left plays a short rematch, and all nine others vanish at once. Passes when
# every player matched the host's state hash to the end, all of it happened, and no two
# processes printed different hashes.
#
#   sh godot/tools/nettest10.sh [SECONDS] [--no-link]
#
# SECONDS of sim time for the first match (default 180, real time). Logs go to
# $NETTEST_LOGS (default $TMPDIR/eclipse-nettest10). GODOT names the binary; NETTEST_PORT
# the UDP port (24690). Run it on an imported project (sh godot/build.sh first).
set -u
export LC_ALL=C
cd "$(dirname "$0")/.."
GODOT=${GODOT:-$(command -v godot || echo /Applications/Godot.app/Contents/MacOS/Godot)}
SECS=180
LINK="--sim-delay 40 --sim-jitter 15 --sim-loss 0.01"
NOLINK=""
for a in "$@"; do
  case "$a" in
    --no-link) LINK=""; NOLINK="--no-link" ;;
    *) SECS=$a ;;
  esac
done
PORT=${NETTEST_PORT:-24690}
LOGS=${NETTEST_LOGS:-${TMPDIR:-/tmp}/eclipse-nettest10}
mkdir -p "$LOGS"
H="$LOGS/host.log"
C="$LOGS/client.log"
P="$LOGS/peers.log"
: >"$H"; : >"$C"; : >"$P"

"$GODOT" --headless --path . -- --net-test host10 --net-port "$PORT" --net-seconds "$SECS" $LINK >"$H" 2>&1 &
HP=$!
"$GODOT" --headless --path . -- --net-test join --ten --net-port "$PORT" --net-seconds "$SECS" $LINK >"$C" 2>&1 &
CP=$!
"$GODOT" --headless --path . -s tools/netpeers.gd -- --peers 8 --net-port "$PORT" --net-seconds "$SECS" $NOLINK >"$P" 2>&1 &
PP=$!
echo "nettest10: host $HP, full client $CP, eight light players $PP, ${SECS}s of play, logs in $LOGS"

LIMIT=$((SECS * 2 + 1200))
START=$(date +%s)
KILLED=0
while kill -0 "$HP" 2>/dev/null; do
  if [ "$KILLED" = 0 ] && grep -q "NETTEST KILL" "$H"; then
    kill -9 "$CP" "$PP" 2>/dev/null
    KILLED=1
  fi
  if [ $(( $(date +%s) - START )) -gt "$LIMIT" ]; then
    echo "nettest10: timed out after ${LIMIT}s"
    kill -9 "$HP" 2>/dev/null
    break
  fi
  sleep 1
done
wait "$HP" 2>/dev/null
HS=$?
kill -9 "$CP" "$PP" 2>/dev/null
wait "$CP" "$PP" 2>/dev/null

# every "HASH match tick hash" line of every process: one hash per match and tick
CHECKS=$(grep -hE "^(NETTEN|NETPEER) HASH" "$H" "$C" "$P" | awk '{print $3, $4, $5}' | sort | uniq -c | wc -l | tr -d ' ')
LINES=$(grep -hE "^(NETTEN|NETPEER) HASH" "$H" "$C" "$P" | wc -l | tr -d ' ')
DIFF=$(grep -hE "^(NETTEN|NETPEER) HASH" "$H" "$C" "$P" | awk '{print $3, $4, $5}' | sort -u | awk '{print $1, $2}' | uniq -d | wc -l | tr -d ' ')
grep -E "^NETTEN (WARN|STOOD|REPORT|PLAYER|REMATCH)|^NETTEST (FAIL|OK)|^NET(DESYNC|DIFFER|EVICT)" "$H"
grep -E "^NETPEER P[^ ]* (WELCOME|SILENT|BROKE|DRIFT|REJOINING|REFUSED|ENDED|QUIT|START)" "$P"
grep "^NETPEER STATUS" "$P" | tail -n 8
grep -E "^NETTEN LINE|^NETTEST FAIL|^NETDESYNC" "$C"
grep -hE "SCRIPT ERROR|^ERROR" -A2 "$H" "$C" "$P" | sort | uniq -c | head -n 20
echo "nettest10: $LINES hashes printed at $CHECKS checkpoints, $DIFF differ"
# every fault must really have happened: five rejoins, one eviction, the lost line back
REJOINS=$(grep -c "START match=1 .*rejoin=true" "$P")
FAULTS=0
if [ "$REJOINS" -ge 5 ] && [ "$(grep -c '^NETEVICT' "$H")" = 1 ] && grep -q "P1-drift START match=1 .*rejoin=true" "$P" \
  && grep -q "P7-quit BROKE" "$P" && grep -q "P7-quit QUIT" "$P" && grep -q "^NETTEN LINE BACK" "$C"; then
  FAULTS=1
else
  echo "nettest10: not every fault happened ($REJOINS rejoins of light players)"
fi
if [ "$FAULTS" = 1 ] && [ "$HS" = 0 ] && grep -q "^NETTEST OK" "$H" && [ "$CHECKS" -gt 0 ] && [ "$DIFF" = 0 ] \
  && ! grep -q "NETDESYNC" "$H" "$C" "$P" && ! grep -q "SCRIPT ERROR" "$H" "$C" "$P"; then
  echo "NETTEST10 PASSED"
  exit 0
fi
echo "NETTEST10 FAILED (host exit $HS)"
exit 1
