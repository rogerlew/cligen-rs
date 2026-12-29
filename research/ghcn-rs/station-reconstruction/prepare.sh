#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
pkg=$PWD/docs/work-packages
h=$pkg/20261226-ghcn/raw/hourly
out=$1
mkdir -p "$out"/{era,prism,solar}
cd "$out"
ln -s "$h/ghcnh-station-list.txt" noaa.txt
ln -s "$h/national/screen-31a49834528e258e" screen
ln -s "$pkg/20261229-station-archive/raw/pilot/stations.duckdb" baseline.duckdb
ln -s "$h/national/panels.duckdb" national.duckdb
ln -s "$h" hourly
ln -s "$pkg/20261229-station-pilot/artifacts/pilot.csv" .
printf '%s\n' "$h"/national/mask-1397b0e217b4e086/dev/*/inputs.parquet |awk -F/ '{print $(NF-1)}'>dev_ids
duckdb -list < "$src/graph.sql"
bash "$src/../temperature-terrain.sh" sites.csv edges.csv "$h/../ned1/2024/ned1-2024.vrt" dem
ln -s "$pkg/20261228-solar-forcing/raw/transfer/apply/inputs/donors.parquet" solar/
bash "$src/prism.sh" prism &
p=$!
bash "$src/era.sh" era
bash "$src/donors.sh" era
wait "$p"
