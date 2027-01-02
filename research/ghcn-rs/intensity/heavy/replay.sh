#!/bin/bash
# Existing frozen I6 run and I3 development scores. No test references needed.
set -euo pipefail
export LC_ALL=C
packages=$PWD/docs/work-packages
src=$PWD/research/ghcn-rs/intensity/heavy
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
pkg=$packages/20261229-heavy-storm-diagnostics
i2=$packages/20261229-hourly-peaks-i2
i3=$packages/20261229-hourly-peaks-i3
i6=$packages/20261229-hourly-peaks-i6
i7=$packages/20261229-hourly-peaks-i7
mkdir -p "$pkg/raw"
run=${1:-"$pkg/raw/replay-$(date -u +%Y%m%dT%H%M%S)-$$"}
mkdir "$run"
run=$(cd "$run" && pwd)
locked=$(cd "${2:-$i6/raw/locked}" && pwd)
dev=$(cd "${3:-$i3/raw/run}/parallel" && pwd)
(cd "$dev" && grep '  scores.parquet$' "$i3/artifacts/outputs.sha256" | shasum -a 256 -c -)
(cd "$locked/parallel"
 shasum -a 256 -c "$i6/artifacts/forecasts.sha256"
 shasum -a 256 -c "$i6/artifacts/scores.sha256")
(cd "$locked/stage"
 for file in us.csv de.csv;do cmp "$file" "$i2/artifacts/$file";done
 sed -E -n -e 's@  hourly/dev/@  hourly/@p' \
   -e 's@  hourly/(spatial|temporal|external)/@  \1/@p' "$i2/artifacts/paired.sha256" > "$run/hourly.sha256"
 test "$(wc -l < "$run/hourly.sha256")" -eq 282
 shasum -a 256 -c "$run/hourly.sha256" > "$run/hourly.log")
cd "$run"
ln -s "$locked/parallel/"{spatial,temporal,external} "$locked/stage" "$i7/artifacts/inventory.csv" .
ln -s "$dev/scores.parquet" dev.parquet
cat "$src/events.sql" "$src/report.sql" |duckdb -csv -bail
for f in "$pkg/artifacts/"*.csv;do cmp "$f" "$(basename "$f")";done
echo "Verified $run"
