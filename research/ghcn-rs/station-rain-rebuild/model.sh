#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH POLARS_MAX_THREADS=1 RAYON_NUM_THREADS=8
exe=$PWD/target/ghcn-rs/release/archive-rain
cd docs/work-packages/20261230-ghcn-rain-rebuild/raw
duckdb -list < "$src/controls.sql"
duckdb -list < "$src/validation.sql"
cmp ids baseline/ids
ln -sfn baseline/reported.parquet reported.parquet
cp baseline/../artifacts/clocks.csv ../artifacts/
bash "$src/bind.sh"
time "$exe" > fits.csv
duckdb -list < "$src/clock-check.sql"
{ echo station,hr,clock_level,tenths,missing,route,weight,before_mm,after_mm;cat receipts/*.csv; } > windows.csv
{ echo station,hr,duration,reported_tenths,applied_tenths;cat trace/*.csv; } > blocks.csv
wc -l blocks.csv windows.csv
