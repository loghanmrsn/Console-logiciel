#!/bin/sh
set -eu
cd "$(dirname "$0")"
export XDG_DATA_HOME="${HOME:?}/ciel-essai-diagnostic"
exec sh ./Lancer_Console_CIEL.sh
