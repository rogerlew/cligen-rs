#!/bin/bash
set -euo pipefail
d=$PWD/docs/work-packages
solar=$d/20261228-solar
r=$PWD/research/ghcn-rs/solar-comparison
fc=$(realpath "$2")
(cd "$solar/raw/fixture"; shasum -a256 -c "$solar/artifacts/fixture.sha256" >/dev/null)
(cd "$fc"; shasum -a256 -c "$solar/artifacts/forecasts.sha256" >/dev/null)
cd "$1"
sed "s|@SOLAR@|$solar|g;s|@SITES@|$d/20261228-ghcnh-imputation/artifacts|g;s|@FC@|$fc|g" "$r/stage.sql" |
  duckdb -no-agent -batch -bail -csv :memory:
mkdir -p bundle
tail -n+2 sites.csv|while IFS=, read -r id rest;do
  [[ "$id" =~ ^US[A-Z0-9]{9}$ ]]
  mkdir -p "bundle/$id"
  echo "COPY (SELECT * EXCLUDE(station) FROM 'masked.parquet' WHERE station='$id' ORDER BY date) TO 'bundle/$id/daily.csv' (header);"
  echo "COPY (FROM 'sites.csv' WHERE station='$id') TO 'bundle/$id/site.csv' (header);"
done |duckdb -no-agent -batch -bail -csv :memory:
