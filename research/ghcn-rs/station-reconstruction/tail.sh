#!/bin/bash
# A local day late on Dec 31 straddles PRISM's UTC-noon boundary.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$1"
mkdir -p tail
sed 's/19960101/20260101/g;s/20251231/20260101/g;s/tmin tmax tdmean ppt/tmin tmax/' "$src/prism.sh" >tail.sh
if [[ ! -s tail.parquet ]];then
bash tail.sh tail
duckdb -list -bail <<'SQL'
COPY (SELECT a.Name AS station,a."tmin (degrees C)"::DOUBLE AS lo,b."tmax (degrees C)"::DOUBLE AS hi
 FROM read_csv('tail/tmin.part',skip=10,header=true) a JOIN read_csv('tail/tmax.part',skip=10,header=true) b
 USING(Name,Date,Longitude,Latitude) WHERE Date='2026-01-01' ORDER BY station) TO 'tail.parquet' (FORMAT PARQUET);
SQL
shasum -a256 tail.parquet|awk '{print $1}'|jq -R '{sha256:.,source:"PRISM tmin and tmax, 800m, day ending 2026-01-01 12 UTC"}' >tail.json
unlink tail/tmin.part
unlink tail/tmax.part
fi
echo "$(jq -r .sha256 tail.json)  tail.parquet"|shasum -a256 -c -
