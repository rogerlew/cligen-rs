#!/bin/bash
# From repository root with the national hourly cache and the I0 timezone tool.
set -euo pipefail
export LC_ALL=C
packages=$PWD/docs/work-packages
pkg=$packages/20261229-station-records
h=$packages/20261226-ghcn/raw/hourly
scripts=$PWD/research/ghcn-rs
export PATH="$h/national/bin:$PATH"
export NODE_PATH=$packages/20261229-hourly-peaks/raw/node_modules
mkdir -p "$pkg/raw"
run=${1:-"$pkg/raw/run-$(date -u +%Y%m%dT%H%M%SZ)-$$"}
mkdir "$run"
cd "$run"
duckdb -csv -bail -readonly "$h/national/panels.duckdb" -c 'SELECT station FROM targets ORDER BY station' > selected.csv
awk -F, '
 BEGIN { print "station,lat,lon"; print "station\tstate\tname" >"names.tsv" }
 FILENAME==ARGV[1] { if(FNR>1) s[$2]=1; next }
 substr($0,1,11) in s {
    printf "%s,%.4f,%.4f\n",substr($0,1,11),substr($0,13,8),substr($0,22,9)
    name=substr($0,42,30);sub(/ +$/,"",name)
    printf "%s\t%s\t%s\n",substr($0,1,11),substr($0,39,2),name >"names.tsv"
 }
' "$h/manifest.csv" "$h/ghcnh-station-list.txt" > stations.csv
grep ' stations.csv$' "$packages/20261229-hourly-peaks/artifacts/inputs.sha256" | shasum -a 256 -c -
node "$scripts/intensity/offsets.cjs" > offsets.csv
duckdb -csv -bail -readonly "$h/national/panels.duckdb" < "$scripts/station-records/inventory.sql"
printf '{"dataset":"annual.parquet","role":"screened support","calendar":"fixed local hour","start_year":1996,"end_year":2025,"sha256":"%s"}\n' "$(shasum -a 256 annual.parquet | cut -d' ' -f1)" > annual.json
for table in station-records element-spans; do
  cmp "$table.csv" "$pkg/artifacts/$table.csv"
done
