#!/bin/bash
set -euo pipefail
h=$PWD/docs/work-packages/20261228-humidity
a=$PWD/docs/work-packages/20261228-ghcnh-imputation/artifacts
r=$PWD/research/ghcn-rs/thermo-comparison
(cd "$h/raw/fixture/inputs";grep -v '  temperature\.' "$h/artifacts/input.sha256"|shasum -a256 -c - >/dev/null)
(cd "$h/raw/fixture/private";shasum -a256 -c "$h/artifacts/truth.sha256" >/dev/null)
(cd "$h/raw/verified/10-1";shasum -a256 -c "$h/artifacts/forecasts.sha256"; cd D;shasum -a256 -c forecast.sha256 >/dev/null)
cd "$1"
sed "s|@HA@|$h/artifacts|g;s|@HS@|$h/raw|g;s|@A@|$a|g" "$r/stage.sql" |duckdb -no-agent -batch -bail -csv :memory:
mkdir -p bundle
tail -n+2 sites.csv|while IFS=, read -r id rest;do
  [[ "$id" =~ ^US[A-Z0-9]{9}$ ]]
  mkdir -p "bundle/$id"
  echo "COPY (SELECT * EXCLUDE(station) FROM 'masked.parquet' WHERE station='$id' ORDER BY date) TO 'bundle/$id/daily.csv' (header);"
  echo "COPY (FROM 'sites.csv' WHERE station='$id') TO 'bundle/$id/site.csv' (header);"
done |duckdb -no-agent -batch -bail -csv :memory:
