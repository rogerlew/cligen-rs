#!/bin/bash
# Extract the earlier donor series only. Drop all contemporary observations.
set -euo pipefail
v=$PWD/research/ghcn-rs
exe=$PWD/target/ghcn-rs/release/ghcn-solar-forcing
a=$PWD/docs/work-packages/20261228-solar-forcing/artifacts
export RAYON_NUM_THREADS=10 POLARS_MAX_THREADS=1
cd "$1"
shasum -a256 -c "$a/inputs.sha256" >/dev/null
mkdir -p transfer outputs
for f in 0 1 2 3 4 confirm apply;do
  base=transfer/$f
  mkdir -p "$base/inputs"
  duckdb -no-agent -batch -bail :memory: <<SQL
SET threads=1;
COPY (SELECT station,lat,lon,341888::int AS start_hour,368192::int AS stop_hour,era
FROM 'folds/$f/inputs/targets.parquet' ORDER BY station) TO '$base/inputs/targets.parquet' (format parquet, compression zstd);
COPY (FROM 'folds/$f/inputs/donors.parquet' WHERE year=2015 ORDER BY station)
 TO '$base/inputs/donors.parquet' (format parquet, compression zstd);
SQL
  "$v/predict-macos.sh" "$exe" "$base" "$PWD/outputs/$f" transfer
done
duckdb -no-agent -csv -batch -bail -readonly archive.duckdb < "$v/solar-forcing/check.sql"
LC_ALL=C shasum -a256 outputs/apply/* transfer/apply/inputs/* > application.sha256
