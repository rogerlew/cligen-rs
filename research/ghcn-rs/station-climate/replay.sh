#!/bin/bash
# Start with the verified station-expanded archive and upstream NOAA caches.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH LC_ALL=C
export POLARS_MAX_THREADS=1 RAYON_NUM_THREADS=${RAYON_NUM_THREADS:-8}
exe=$PWD/target/ghcn-rs/release/archive-rain
raw=$PWD/docs/work-packages/20261230-ghcn-climate/raw
if [[ -f $raw/output/climate.duckdb ]];then
 (cd "$raw/output";shasum -a256 -c climate.duckdb.sha256)
 (cd "$raw";duckdb -readonly -list output/climate.duckdb < "$src/check.sql")
 exit
fi
if [[ -e $raw/output/build.duckdb ]];then
 echo "Resume the existing build using assemble.sh (if needed), finish.sh and publish.sh." >&2;exit 1
fi
bash "$src/init.sh"
cd "$raw"
for step in daily extremes episodes controls;do duckdb -list -bail < "$src/$step.sql";done
bash "$src/bind.sh"
bash "$src/clock.sh"
time "$exe" > fits.csv
duckdb -list -bail < "$src/clock-check.sql"
bash "$src/i7.sh"
bash "$src/assemble.sh"
bash "$src/finish.sh"
bash "$src/publish.sh"
