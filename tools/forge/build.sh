#!/bin/sh
# Builds tools/forge/build/forge. C++17, no dependencies beyond the vendored stb_image_write.h.
set -e
cd "$(dirname "$0")"
CXX=${CXX:-clang++}
FLAGS="-std=c++17 -O3 -pthread -fno-math-errno -Wall -Wno-unused-function -iquote src"
mkdir -p build/obj
pids=""
objs=""
for f in src/*.cpp assets/*.cpp; do
    o="build/obj/$(echo "$f" | tr '/' '_' | sed 's/\.cpp$/.o/')"
    objs="$objs $o"
    # rebuild when the source or any header changed
    if [ ! -f "$o" ] || [ "$f" -nt "$o" ] || [ -n "$(find src assets -name '*.h' -newer "$o" 2>/dev/null | head -1)" ]; then
        $CXX $FLAGS -c "$f" -o "$o" &
        pids="$pids $!"
    fi
done
for p in $pids; do wait "$p" || exit 1; done
$CXX $FLAGS $objs -o build/forge
echo "built tools/forge/build/forge"
