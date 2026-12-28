#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$1"
mkdir -p data/bundle
duckdb -no-agent -csv -bail :memory: <"$src/stage.sql"
tail -n+2 data/sites.csv|while IFS=, read -r id rest;do
 [[ "$id" =~ ^US[A-Z0-9]{9}$ ]]
 mkdir -p "data/bundle/$id"
 echo "COPY (SELECT * EXCLUDE(station) FROM 'data/masked.parquet' WHERE station='$id' ORDER BY date) TO 'data/bundle/$id/daily.csv' (header);"
 echo "COPY (FROM 'data/sites.csv' WHERE station='$id') TO 'data/bundle/$id/site.csv' (header);"
done|duckdb -no-agent -batch -bail -csv :memory:
(cd data;shasum -a256 keys.csv masked.parquet truth.parquet native.parquet sites.csv counts.csv) >fixture.sha256
