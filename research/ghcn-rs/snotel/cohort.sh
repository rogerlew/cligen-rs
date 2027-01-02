#!/bin/bash
# Replay the small control panel before building the wider development database.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
pkg=$PWD/docs/work-packages/20261229-snotel
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$PWD/target/ghcn-rs"}
export POLARS_MAX_THREADS=1 LC_ALL=C
export PATH="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
exe="$CARGO_TARGET_DIR/release/ghcn-snotel"
bash "$src/pilot.sh"
cd "${CACHE:-$pkg/raw}"
bash "$src/cohort-inputs.sh" "$PWD"
cd cohort
time duckdb -list <"$src/panel.sql"
cmp pilot/counts.csv "$pkg/artifacts/cohort-counts.csv"
time "$exe" pilot
out=pilot/staged-$$.duckdb
time duckdb -list "$out" <"$src/score.sql"
for f in gauges.csv scores.csv;do
 cmp "pilot/$f" "$pkg/artifacts/cohort-$f"
done
mv "$out" pilot/dev.duckdb
echo "$PWD/pilot/dev.duckdb"
