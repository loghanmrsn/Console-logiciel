#!/bin/sh
set -eu
cd "$(dirname "$0")"
if [ ! -x ./console-ciel-arm64 ]; then
    chmod u+x ./console-ciel-arm64
fi
export CIEL_CONTROLS="${CIEL_CONTROLS:-$PWD/commandes.ini}"
# Keep OS security updates first, with packaged fallback libraries on Pi OS.
if [ -d "$PWD/lib" ]; then
    export LD_LIBRARY_PATH="${LD_LIBRARY_PATH:+$LD_LIBRARY_PATH:}/usr/lib/aarch64-linux-gnu:$PWD/lib"
fi
exec ./console-ciel-arm64
