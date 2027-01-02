#!/bin/bash
# Run from the repository root. Never publish over a prior database.
set -euo pipefail
export LC_ALL=C POLARS_MAX_THREADS=1
crate=$PWD/research/ghcn-rs
src=$crate/station-reconstruction
pkg=$PWD/docs/work-packages/20261229-station-reconstruction
cache=${CACHE:-"$pkg/raw"}
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$PWD/target/ghcn-rs"}
export PATH="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
bin=$CARGO_TARGET_DIR/release
run=${1:-"$pkg/raw/run-$(date -u +%Y%m%dT%H%M%SZ)-$$"}
[[ $run == /* && $cache == /* && $bin == /* ]]
if [[ ! -f $cache/sites.csv ]]; then bash "$src/prepare.sh" "$cache"; fi
mkdir "$run"
mkdir "$run/solar" "$run/database"
bash "$src/bind.sh" "$cache/code"
cargo build --release --locked --manifest-path "$cache/code/Cargo.toml"
cargo build --release --locked --manifest-path "$crate/Cargo.toml" --bin ghcn-solar-forcing
exe=$bin/ghcn-reconstruct
if [[ ! -e $cache/grid.ready ]];then
 bash "$src/pack-prism.sh" "$cache/prism"
 bash "$src/tail.sh" "$cache"
 (cd "$cache"; "$exe" grid; "$exe" donors)
 touch "$cache/grid.ready"
fi
cd "$run"
for key in hourly screen baseline.duckdb sites.csv edges.csv pilot.csv grid dem prism tail.parquet tail.json;do
 ln -s "$cache/$key" .
done
ln -s "$cache/solar/donors.parquet" solar/
# Hash the exact model inputs including donor panels. Validate the forcing
# cache before inference. Only the staged development IDs enter this run.
{
 echo filename,digest
 {
 shasum -a256 baseline.duckdb sites.csv edges.csv pilot.csv dem/topography solar/donors.parquet prism/grid.parquet tail.parquet grid/*.parquet
 awk -F, 'NR>1{print "screen/"$2"/panels.parquet"}' edges.csv|sort -u|xargs shasum -a256
 (cd "$src";shasum -a256 *.sql *.rs *.sh *.mjs kernels.sha256 ../station-archive/wind.sql ../Cargo.lock)
 } |awk '{print $2","$1}'
} > inputs.csv
duckdb -list -bail -c "SELECT if(count(*)=404 AND bool_and(digest=sha256),'pass',error('grid digest')) AS grid
 FROM read_json_auto('grid/*.json') JOIN 'inputs.csv' i ON i.filename='grid/'||cell||'.parquet'"
"$exe" stage
duckdb -list < "$crate/station-archive/wind.sql"
duckdb -list < "$src/preflight.sql"
duckdb -list < "$src/solar.sql"
"$bin/ghcn-solar-forcing" predict "$run/solar" "$run/energy" transfer
"$exe" rain
"$exe" wind
"$exe" thermal
duckdb -list database/pending.duckdb < "$src/publish.sql"
cd database
duckdb -list -readonly pending.duckdb < "$src/check.sql"
for output in coverage.csv changes.csv hourly-checks.csv; do
 if [[ -e $pkg/artifacts/$output ]];then cmp "$output" "$pkg/artifacts/$output";fi
done
mv pending.duckdb climate.duckdb
shasum -a256 climate.duckdb >climate.duckdb.sha256
printf '%s/climate.duckdb\n' "$PWD"
