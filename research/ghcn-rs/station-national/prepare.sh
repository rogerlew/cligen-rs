#!/bin/bash
# Run by replay.sh from the repository root, with an empty cache on first use.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
pkg=$PWD/docs/work-packages
pilot=$pkg/20261229-station-reconstruction/raw
h=$pkg/20261226-ghcn/raw/hourly
out=$1
exe=$2
mkdir -p "$out"/{era,grid,prism,solar}
cd "$out"
if [[ ! -f sites.csv ]];then
 ln -s "$h/ghcnh-station-list.txt" noaa.txt
 ln -s "$h/national/screen-31a49834528e258e" screen
 ln -s "$h/national/panels.duckdb" national.duckdb
 ln -s "$h" hourly
 ln -s "$pkg/20261229-station-records/artifacts/station-records.csv" .
 ln -s "$pkg/20261229-hourly-peaks/raw/factors.parquet" .
 ln -s "$pkg/20261228-solar-forcing/raw/transfer/apply/inputs/donors.parquet" solar/
 printf '%s\n' "$h"/national/mask-1397b0e217b4e086/dev/*/inputs.parquet |awk -F/ '{print $(NF-1)}'>dev_ids
 duckdb -list roster.duckdb < "$src/roster.sql"
fi
if [[ ! -s dem/topography ]];then
 duckdb -list < "$src/graph.sql"
 bash "$src/../temperature-terrain.sh" sites.csv edges.csv "$h/../ned1/2024/ned1-2024.vrt" dem
fi
if [[ ! -f grid.ready ]];then
 (bash "$src/solar.sh" "$out"; "$exe" sun) &
 sun_pid=$!
 bash "$src/prism.sh" "$out" "$pilot" &
 prism_pid=$!
 bash "$src/era.sh" "$out" "$pilot"
 "$exe" grid
 "$exe" donors
 wait "$sun_pid"
 wait "$prism_pid"
 touch grid.ready
fi
