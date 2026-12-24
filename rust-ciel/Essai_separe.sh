#!/bin/sh
set -eu
cd "$(dirname "$0")"
export XDG_DATA_HOME="${HOME:?}/ciel-essai-enquetes"
exec sh ./Lancer_Console_CIEL.sh
