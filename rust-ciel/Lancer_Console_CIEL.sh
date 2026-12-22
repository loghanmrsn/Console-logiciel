#!/bin/sh
set -eu
cd "$(dirname "$0")"
if [ ! -x ./console-ciel-arm64 ]; then
    chmod u+x ./console-ciel-arm64
fi
exec ./console-ciel-arm64
