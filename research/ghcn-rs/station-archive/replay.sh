#!/bin/bash
# Run from the repository root. A fresh directory keeps failed builds private.
set -euo pipefail
export LC_ALL=C
pkg=$PWD/docs/work-packages
hourly=$pkg/20261226-ghcn/raw/hourly
national=$hourly/national
db=$national/bin/duckdb
i0=$pkg/20261229-hourly-peaks
pilot=$pkg/20261229-station-pilot
archive=$pkg/20261229-station-archive
crate=$PWD/research/ghcn-rs
scripts=$crate/station-archive
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$PWD/target/ghcn-rs"}
export POLARS_MAX_THREADS=1
cargo build --locked --release --manifest-path "$crate/Cargo.toml" --bin ghcn-station-archive
mkdir -p "$archive/raw"
run=${1:-"$archive/raw/run-$(date -u +%Y%m%dT%H%M%SZ)-$$"}
mkdir "$run"
cd "$run"
ln -s "$pilot/artifacts/pilot.csv" "$i0/raw/dev.parquet" "$i0/raw/factors.parquet" .
ln -s "$hourly/ghcnh-station-list.txt" stations.txt
ln -s "$national/screen-31a49834528e258e" screen
grep ' dev.parquet$' "$i0/artifacts/inputs.sha256" | shasum -a 256 -c -
grep ' factors.parquet$' "$i0/artifacts/outputs.sha256" | shasum -a 256 -c -
"$db" -list -readonly "$national/panels.duckdb" < "$scripts/preflight.sql"
cmp support.csv "$archive/artifacts/support.csv"
"$CARGO_TARGET_DIR/release/ghcn-station-archive" "$hourly"
"$db" -list < "$scripts/wind.sql"
{
    echo source,sha256
    shasum -a 256 pilot.csv stations.txt factors.parquet dev.parquet support.csv \
        "$hourly/manifest.csv" "$crate/Cargo.lock" "$crate/src/screen.rs" \
        "$crate/src/national_input.rs" "$crate/src/bin/ghcn-station-archive.rs" "$scripts"/*.sql |
        awk '{sub(/^.*\//,"",$2); print $2 "," $1}'
} > inputs.csv
"$db" -list pending.duckdb < "$scripts/archive.sql"
"$db" -list -readonly pending.duckdb < "$scripts/check.sql"
# Logical table identities are independent of DuckDB block placement.
for table in identity sources stations metadata support daily month_support humidity_monthly wind_support wind_sectors fields details station_documents; do
    "$db" -list -readonly pending.duckdb -c "COPY (SELECT to_json(t) AS row_json FROM $table t ORDER BY ALL) TO '/dev/stdout' (FORMAT CSV,HEADER false)" |
        shasum -a 256 | awk -v table="$table" '{print $1 "  " table}'
done > logical.sha256
for file in coverage.csv dispositions.csv logical.sha256; do
    if test -e "$archive/artifacts/$file"; then
        cmp "$file" "$archive/artifacts/$file"
    fi
done
mv pending.duckdb stations.duckdb
shasum -a 256 stations.duckdb > stations.duckdb.sha256
printf '%s/stations.duckdb\n' "$PWD"
