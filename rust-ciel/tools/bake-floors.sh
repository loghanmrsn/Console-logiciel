#!/bin/sh
# Offline only. Match the fixed SDL projection (1400 x 920 at zoom 0.64).
set -eu
cd "$(dirname "$0")/../assets"
mkdir -p compact
for map in rooms/hardware rooms/storage rooms/ethernet ateliers/studio; do
    convert "$map.png" -filter Triangle -resize '896x589!' -strip "compact/${map##*/}.png"
done

# Ten local shops use a separate fixed zoom of 0.68.
for map in bakery grocery pharmacy post cafe mayor media library flowers restaurant; do
    convert "rooms/$map.png" -filter Triangle -resize '952x626!' -strip "compact/$map.png"
done
