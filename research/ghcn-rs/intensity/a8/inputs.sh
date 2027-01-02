#!/bin/bash
set -euo pipefail
root=$PWD
pk=$root/docs/work-packages
a7=$pk/20261230-station-alpha-a7
raw=$pk/20261230-station-alpha-a8/raw
db=$pk/20261230-ghcn-rain-rebuild/raw/output/climate.duckdb
mkdir -p "$raw"/{run,draw}
(cd "$a7/raw";shasum -a256 --quiet -c ../artifacts/inputs.sha256;shasum -a256 --quiet -c ../artifacts/forecasts.sha256)
cd "$raw"
if [[ -L dispersion.parquet ]]; then unlink dispersion.parquet; fi
for f in donors.parquet queries.parquet bins native days.parquet mx.parquet adjusted.parquet us.csv;do ln -sfn "$a7/raw/$f" "$f";done
ln -sf "$a7/artifacts/sites.csv" sites.csv
duckdb -readonly "$db" -csv < "$root/research/ghcn-rs/intensity/a8/inputs.sql" >inputs.log
