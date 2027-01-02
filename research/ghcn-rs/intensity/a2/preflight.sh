#!/bin/bash
set -euo pipefail
pkg=$PWD/docs/work-packages/20261230-station-alpha-a2
a1=$PWD/docs/work-packages/20261230-station-alpha-a1
i2=$PWD/docs/work-packages/20261229-hourly-peaks-i2
src=$PWD/research/ghcn-rs/intensity/a1
mkdir -p "$pkg/raw"
(cd "$a1/raw" && shasum -a256 -c "$pkg/artifacts/inputs.sha256")
(cd "$i2/artifacts" && shasum -a256 -c "$pkg/artifacts/metadata.sha256")
cd "$pkg/raw"
ln -sf "$a1/raw/days.parquet" days.parquet
ln -sf "$a1/raw/predictions.parquet" baseline.parquet
duckdb -csv < "$src/preflight.sql" > preflight.log
cmp inventory.csv "$a1/artifacts/inventory.csv"
duckdb -csv -c "COPY (SELECT station,y,m,dom,omitted FROM 'baseline.parquet' WHERE model='Local' ORDER BY y,omitted,station,m,dom) TO 'requests.parquet' (FORMAT PARQUET)"
