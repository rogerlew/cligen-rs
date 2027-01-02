#!/bin/bash
set -euo pipefail
src=$1
dest=$2
mkdir -p "$dest/bundle"
cp "$src"/{truth.parquet,keys.csv,native.parquet,sites.csv,counts.csv} "$dest/"
duckdb -no-agent -batch -bail -csv :memory: <<SQL
SET threads=1;
COPY (SELECT * REPLACE (if(solar_mj BETWEEN 1 AND 30,solar_mj,NULL) AS solar_mj)
FROM '$src/masked.parquet' ORDER BY station,date)
TO '$dest/masked.parquet' (format parquet,compression zstd);
SELECT count(old.solar_mj) old_visible,count(new.solar_mj) new_visible
FROM '$src/masked.parquet' old JOIN '$dest/masked.parquet' new USING(station,date);
SELECT IF(count(*)=1008 AND count(solar_mj)=0,'ok',error('keys')) AS checks
FROM '$src/keys.csv' JOIN '$dest/masked.parquet' USING(station,date);
SQL
cd "$dest"
tail -n+2 sites.csv|while IFS=, read -r id rest;do
  [[ "$id" =~ ^US[A-Z0-9]{9}$ ]]
  mkdir -p "bundle/$id"
  echo "COPY (SELECT * EXCLUDE(station) FROM 'masked.parquet' WHERE station='$id' ORDER BY date) TO 'bundle/$id/daily.csv' (header);"
  echo "COPY (FROM 'sites.csv' WHERE station='$id') TO 'bundle/$id/site.csv' (header);"
done |duckdb -no-agent -batch -bail -csv :memory:
