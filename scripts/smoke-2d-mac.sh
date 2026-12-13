#!/bin/sh
# Run the real renderer in an invisible, non-activating Cocoa window. Miniquad
# 0.4.11 unconditionally activates its app, even when launched with open -g.
# Isolate the backend change from normal builds, Cargo.lock and Cargo's cache.
#
#   sh scripts/smoke-2d-mac.sh               build, then capture $TMPDIR/vale-*.png
#   sh scripts/smoke-2d-mac.sh --build-only  build and print the binary's path
#
# ECLIPSE_SMOKE_HERO (0-9) and ECLIPSE_SMOKE_STEPS pass through to the game.
set -eu
cd "$(dirname "$0")/.."
[ "$(uname)" = Darwin ] || { echo "macOS only" >&2; exit 1; }
cargo fetch --locked
work=$(mktemp -d /tmp/eclipse-smoke.XXXXXX)
trap 'rm -rf "$work"' EXIT
cp Cargo.toml Cargo.lock build.rs "$work/"
ln -s "$PWD/src" "$PWD/assets" "$work/"
python3 - "$work" <<'PY'
from pathlib import Path
import json, shutil, subprocess, sys
metadata = json.loads(subprocess.check_output(["cargo", "metadata", "--locked", "--format-version=1"]))
mq, = [p for p in metadata["packages"] if p["name"] == "miniquad"]
dst = Path(sys.argv[1]) / "miniquad"
shutil.copytree(Path(mq["manifest_path"]).parent, dst)
file = dst / "src/native/macos.rs"
code = file.read_text()
for old, new in [
    ('set_ivar("activated", false)', 'set_ivar("activated", true)'),
    ('NSApplicationActivationPolicy::NSApplicationActivationPolicyRegular\n            as i64', '2_i64'),
    ('msg_send_![window, orderFront: nil];', ''),
    ('let () = msg_send![window, makeKeyAndOrderFront: nil];', ''),
]:
    if code.count(old) != 1:
        sys.exit("Miniquad window setup changed, skipping capture to avoid taking focus")
    code = code.replace(old, new)
file.write_text(code)
PY
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}/smoke-2d"
cargo build --release --offline --manifest-path "$work/Cargo.toml" \
    --config "patch.crates-io.miniquad.path='$work/miniquad'"
bin="$CARGO_TARGET_DIR/release/eclipse-lanes"
if [ "${1:-}" = --build-only ]; then
    echo "$bin"
    exit 0
fi
ECLIPSE_SMOKE=1 "$bin"
