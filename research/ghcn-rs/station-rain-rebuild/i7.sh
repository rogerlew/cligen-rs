#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
pk=$PWD/docs/work-packages
export PATH=$pk/20261226-ghcn/raw/hourly/national/bin:$PATH POLARS_MAX_THREADS=1 RAYON_NUM_THREADS=${RAYON_NUM_THREADS:-8}
exe=$PWD/target/ghcn-rs/release/archive-i7
cd "$pk/20261230-ghcn-rain-rebuild/raw"
duckdb -readonly -list weather.duckdb < "$src/i7.sql"
cd i7
ln -sfn "$pk/20261229-hourly-peaks-i6/raw/locked/stage" stage
i2=$pk/20261229-hourly-peaks-i2/artifacts
cmp stage/events.csv "$i2/events.csv"
sed -En 's@  (hourly|reference)/dev/@  \1/@p' "$i2/paired.sha256" > donors.sha256
test "$(wc -l <donors.sha256)" -eq 236
(cd stage;shasum -a256 -c --quiet "$OLDPWD/donors.sha256")
duckdb -list < "$src/../snotel/climate/i7/support.sql"
time "$exe"
cmp mask.csv selected.csv
cp factors.csv ../../artifacts/i7.csv
