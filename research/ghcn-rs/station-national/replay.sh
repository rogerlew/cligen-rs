#!/bin/bash
# Rebuild every station from the screened NOAA archive. A fresh output
# directory keeps both the national release and the pilot immutable.
set -euo pipefail
export LC_ALL=C POLARS_MAX_THREADS=1
pkg=$PWD/docs/work-packages/20261229-station-national
src=$PWD/research/ghcn-rs/station-national
cache=${CACHE:-"$pkg/raw"}
run=${1:-"$pkg/raw/run-$(date -u +%Y%m%dT%H%M%SZ)-$$"}
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$PWD/target/ghcn-rs"}
export PATH="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
exe=$CARGO_TARGET_DIR/release/ghcn-national-climate
[[ $cache == /* && $run == /* && $exe == /* ]]
bash "$src/bind.sh" "$cache/code"
cargo build --release --locked --manifest-path "$cache/code/Cargo.toml"
bash "$src/prepare.sh" "$cache" "$exe"
mkdir "$run"
cd "$run"
mkdir database
for key in hourly screen roster.duckdb sites.csv edges.csv station-records.csv national.duckdb grid dem prism tail.parquet sun solar factors.parquet dev_ids noaa.txt;do
 ln -s "$cache/$key" .
done
bash "$src/inputs.sh"
time "$exe" stage
duckdb -list < "$src/wind.sql"
duckdb -list < "$src/preflight.sql"
cmp inventory.csv "$pkg/artifacts/inventory.csv"
for step in rain wind solar thermal;do
 echo "$step"
 time "$exe" "$step"
done
time duckdb -list database/pending.duckdb < "$src/publish.sql"
cd database
time duckdb -list -readonly pending.duckdb < "$src/check.sql"
for output in coverage.csv changes.csv hourly-checks.csv origins.csv;do
 if [[ -f $pkg/artifacts/$output ]];then cmp "$output" "$pkg/artifacts/$output";fi
done
mv pending.duckdb climate.duckdb
shasum -a256 climate.duckdb >climate.duckdb.sha256
printf '%s/climate.duckdb\n' "$PWD"
