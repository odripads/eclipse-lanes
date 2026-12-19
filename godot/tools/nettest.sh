#!/bin/sh
# The online test: two headless Eclipse processes play one match against each other over
# localhost through the whole client (net_test.gd), each giving its hero scripted orders.
# The host checks the client's state hash every 30 ticks. Once the client has matched the
# end tick, the host prints NETTEST KILL; this script kills the client (kill -9, no
# goodbye) and the host checks that the match waits a moment, plays on, and hands the
# client's hero to the bots. Passes on the host's NETTEST OK and on equal NETTEST HASH
# lines from both processes.
#
#   sh godot/tools/nettest.sh [SECONDS] [--no-link]
#
# SECONDS of sim time before the kill (default 180, real time). The link simulator is on
# by default on both peers, like a line across Indonesia: 40 ms one way, +-15 ms of jitter
# and 1% loss (--no-link turns it off). Logs go to $NETTEST_LOGS (default
# $TMPDIR/eclipse-nettest). GODOT names the binary; NETTEST_PORT the UDP port (24690).
# Run it on an imported project (sh godot/build.sh first).
set -u
export LC_ALL=C
cd "$(dirname "$0")/.."
GODOT=${GODOT:-$(command -v godot || echo /Applications/Godot.app/Contents/MacOS/Godot)}
SECS=180
LINK="--sim-delay 40 --sim-jitter 15 --sim-loss 0.01"
for a in "$@"; do
  case "$a" in
    --no-link) LINK="" ;;
    *) SECS=$a ;;
  esac
done
PORT=${NETTEST_PORT:-24690}
LOGS=${NETTEST_LOGS:-${TMPDIR:-/tmp}/eclipse-nettest}
mkdir -p "$LOGS"
H="$LOGS/host.log"
C="$LOGS/client.log"
: >"$H"
: >"$C"

"$GODOT" --headless --path . -- --net-test host --net-port "$PORT" --net-seconds "$SECS" $LINK >"$H" 2>&1 &
HP=$!
"$GODOT" --headless --path . -- --net-test join --net-ip 127.0.0.1 --net-port "$PORT" --net-seconds "$SECS" $LINK >"$C" 2>&1 &
CP=$!
echo "nettest: host pid $HP, client pid $CP, ${SECS}s of play, logs in $LOGS"

# a watchdog: world builds, loading and play, then the kill and the bots' takeover
LIMIT=$((SECS * 2 + 900))
START=$(date +%s)
KILLED=0
while kill -0 "$HP" 2>/dev/null; do
  if [ "$KILLED" = 0 ] && grep -q "NETTEST KILL" "$H"; then
    kill -9 "$CP" 2>/dev/null
    KILLED=1
    echo "nettest: killed the client at $(grep -m1 'NETTEST SYNC' "$H")"
  fi
  if [ $(( $(date +%s) - START )) -gt "$LIMIT" ]; then
    echo "nettest: timed out after ${LIMIT}s"
    kill -9 "$HP" 2>/dev/null
    break
  fi
  sleep 1
done
wait "$HP" 2>/dev/null
HS=$?
kill -9 "$CP" 2>/dev/null
wait "$CP" 2>/dev/null

grep "^NETTEST HASH" "$H" | sort >"$LOGS/host.hash"
grep "^NETTEST HASH" "$C" | sort >"$LOGS/client.hash"
BOTH=$(comm -12 "$LOGS/host.hash" "$LOGS/client.hash" | wc -l | tr -d ' ')
DIFF=$(join -j 3 -o 1.3,1.4,2.4 "$LOGS/host.hash" "$LOGS/client.hash" 2>/dev/null | awk '$2 != $3' | wc -l | tr -d ' ')
grep -E "^NETTEST (STATUS|SYNC|FAIL|OK)|^NETDESYNC" "$H" | tail -n 8
grep -E "^NETTEST (FAIL)|^NETDESYNC" "$C"
echo "nettest: $BOTH checkpoint hashes printed by both peers, $DIFF differ"
if [ "$HS" = 0 ] && grep -q "^NETTEST OK" "$H" && [ "$BOTH" -gt 0 ] && [ "$DIFF" = 0 ] && ! grep -q "NETDESYNC" "$H" "$C"; then
  echo "NETTEST PASSED"
  exit 0
fi
echo "NETTEST FAILED (host exit $HS)"
exit 1
