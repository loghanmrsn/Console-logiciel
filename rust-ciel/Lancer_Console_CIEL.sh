#!/bin/sh
set -eu
cd "$(dirname "$0")"
if [ ! -x ./console-ciel-arm64 ]; then
    chmod u+x ./console-ciel-arm64
fi
export CIEL_CONTROLS="${CIEL_CONTROLS:-$PWD/commandes.ini}"
exec ./console-ciel-arm64
