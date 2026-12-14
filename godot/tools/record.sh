#!/bin/sh
# Records the whole screen to $1 with macOS screencapture until it gets SIGINT (Recorder
# in scripts/recorder.gd sends it). screencapture stops when a key arrives on stdin, so its
# stdin is a pipe that never writes. Its pid goes to $2 so the game can stop it cleanly
# (SIGINT lets it finish the .mov). Capped at 4 hours.
out="$1"
pidfile="$2"
tail -f /dev/null | /usr/sbin/screencapture -v -C -k -V 14400 "$out" &
sc=$!
echo "$sc" > "$pidfile"
wait "$sc"
pkill -P $$ tail 2>/dev/null
rm -f "$pidfile"
