#!/bin/sh
set -eu
cd "$(dirname "$0")"
case "${1-}" in
    --essai) export XDG_DATA_HOME="${HOME:?}/ciel-essai-diagnostic" ;;
    "") ;;
    *) echo "Utilisation : sh Lancer_FPS.sh [--essai]" >&2; exit 2 ;;
esac
test -x ./console-ciel-fps-arm64 || chmod u+x ./console-ciel-fps-arm64
exec ./console-ciel-fps-arm64
