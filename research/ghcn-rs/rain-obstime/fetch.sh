#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH
pk=$PWD/docs/work-packages
raw=$pk/20261230-ghcn-rain-obstime/raw
mkdir -p "$raw"/{transport,cache,code/examples} "$raw/../artifacts"
cd "$raw"
ln -sfn "$pk/20261230-ghcn-rain-combined/raw" prior
ln -sfn prior/sites.csv sites.csv
duckdb -list -bail :memory: < "$src/daily.sql"
xargs -P 8 -n 1 bash -ec '
id=$1
if [[ -s cache/$id.parquet && -s cache/$id.json ]];then exit 0;fi
dst=transport/$id.csv.gz
if [[ -s $dst ]] && gzip -t "$dst";then exit 0;fi
curl --fail --silent --show-error --location --max-time 90 --retry 4 --retry-delay 3 "https://www.ncei.noaa.gov/pub/data/ghcn/daily/by_station/$id.csv.gz" -o "$dst.tmp"
gzip -t "$dst.tmp" && mv "$dst.tmp" "$dst"
' _ < ids
