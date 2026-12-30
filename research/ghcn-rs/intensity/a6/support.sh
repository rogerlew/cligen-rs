#!/bin/bash
set -euo pipefail
pk=$PWD/docs/work-packages
raw=$pk/20261230-station-alpha-a6/raw
src=$PWD/research/ghcn-rs/intensity/a6
for network in ghcn snotel; do
  db=$pk/20261230-ghcn-rain-rebuild/raw/output/climate.duckdb
  if [[ $network = snotel ]];then db=$pk/20261230-snotel-porter/raw/snotel-climate-v3.duckdb;fi
  mkdir -p "$raw/$network"
  (cd "$raw/$network"; duckdb -readonly -csv "$db" < "$src/support.sql" > support.log)
  cp "$raw/$network/support.csv" "$raw/$network.csv"
done
cd "$raw"
{
 cat "$src/gauge.sql"
 for ((i=0; i<=651; i+=64));do echo "SET VARIABLE lo=$i;";cat "$src/gauge-batch.sql";done
 cat "$src/gauge-end.sql"
} | duckdb -readonly -csv "$db" > gauge.log
