#!/bin/bash
set -euo pipefail
root=$PWD
src=$root/research/ghcn-rs/intensity/a7
raw=$root/docs/work-packages/20261230-station-alpha-a7/raw
a1=$root/target/release/station-alpha-a1
bin=$root/target/ghcn-rs/release/ghcn-alpha-a2
export POLARS_MAX_THREADS=1
cd "$raw"
shasum -a256 --quiet -c ../artifacts/inputs.sha256
"$bin" --factors
cmp factors.csv ../artifacts/factors.csv
for kind in mx adjusted;do
 "$a1" "forward-a7-$kind" "$raw" "$raw" > "$kind.log" 2>&1
 duckdb -c "COPY (FROM read_csv('$kind.tmp',header=true)) TO '$kind.parquet' (FORMAT PARQUET)"
 rm "$kind.tmp"
done
time "$bin" --validate-transfer > transfer.log 2>&1
shasum -a256 dispersion.parquet mx.parquet adjusted.parquet mx.samples displays.samples folds.csv support.csv > forecasts.sha256
