#!/bin/bash
set -euo pipefail
pk=$PWD/docs/work-packages
a1=$pk/20261230-station-alpha-a1
a5=$pk/20261230-station-alpha-a5
raw=$pk/20261230-station-alpha-a6/raw
mkdir -p "$raw/noaa" "$raw/bins"
(cd "$a1/raw";shasum -a256 -c "$a1/artifacts/fixture.sha256")
(cd "$a5/raw";grep -E '  (annual.csv|sites|us.csv)$' ../artifacts/inputs.sha256 | shasum -a256 -c -)
awk 'NR==FNR{keep[$1]=1;next}($1 in keep)' "$a1/raw/sites" "$a5/raw/sites" >"$raw/sites"
awk -F, 'NR==FNR{split($0,x," ");keep[x[1]]=1;next}($1 in keep){print $2,$3,$4}' "$raw/sites" "$a5/raw/annual.csv" > "$raw/noaa/selected"
test "$(wc -l < "$raw/sites")" -eq 118
ln -sfn "$a5/raw/noaa" "$raw/noaa/files"
ln -sf "$a5/raw/us.csv" "$raw/us.csv"
ln -sf "$a1/raw/days.parquet" "$raw/development.parquet"
ln -sf "$a5/raw/train.parquet" "$raw/earlier.parquet"
cd "$raw"
duckdb -csv -c "COPY (SELECT station,((dense_rank() OVER (ORDER BY state)-1)%5)::INTEGER AS grp,state,lat,lon FROM 'us.csv' SEMI JOIN 'development.parquet' USING(station) ORDER BY station) TO 'sites.csv' (HEADER);"
