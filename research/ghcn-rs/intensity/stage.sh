#!/bin/bash
# From project root. Downloads the pinned data archive on cache miss.
set -euo pipefail
export LC_ALL=C
src=$(cd "$(dirname "$0")" && pwd)
h=$PWD/docs/work-packages/20261226-ghcn/raw/hourly
export PATH="$h/national/bin:$PATH"
mkdir -p "$1"
cd "$1"
if [[ ! -e maps.zip ]];then
  curl -fLsS --retry 3 https://ndownloader.figshare.com/files/12407516 -o maps.tmp
  mv maps.tmp maps.zip
fi
shasum -a 256 -c <<EOF
a33f861200e32e80d5615bba1350ceeb8b0f5e6a6ffdc18b2d1715a3293d7b4b  maps.zip
272ed20f3dc151f8e11b4abc9ebb7b0f02082fa1472852355bd08678758b4588  $h/manifest.csv
ff451fafc8f251560029e9ed31ebf0f4d12a2ddd492516c0b166c3744cad182a  $h/ghcnh-station-list.txt
EOF
gdal_translate -q -of ENVI "/vsizip/$PWD/maps.zip/Beck_KG_V1_present_0p083.tif" kg.bin
echo 'bce9911d911b2e9ab27e554543cdf9469bf51120ac49c022dceba17b27883929  kg.bin' | shasum -a 256 -c -
awk -F, '
 BEGIN { print "station,lat,lon" }
 FILENAME==ARGV[1] { if(FNR>1) s[$2]=1; next }
 substr($0,1,11) in s {printf "%s,%.4f,%.4f\n",substr($0,1,11),substr($0,13,8),substr($0,22,9)}
' "$h/manifest.csv" "$h/ghcnh-station-list.txt" > stations.csv
duckdb -no-agent -csv -bail -readonly "$h/national/masked.duckdb" <<'SQL'
SET threads=1;
CREATE TEMP TABLE dev AS SELECT station, date_diff('hour',timestamp '1980-01-01', first_hour)::integer as hr, vals
FROM inputs WHERE role='dev' AND element='precipitation' ORDER BY station;
SELECT IF(count(*)=202 AND count(distinct station)=202 AND sum(len(vals))=38820389
 AND sum(list_count(vals))=35765427 AND min(hr)=143068 AND max(hr+len(vals)-1)=403247,
 'passed',error('unexpected masked development data')) AS preflight FROM dev;
COPY (SELECT station FROM dev ORDER BY station) TO 'selected.csv' (HEADER);
COPY (SELECT * FROM dev ORDER BY station) TO 'dev.parquet' (FORMAT PARQUET,COMPRESSION ZSTD);
SQL
if [[ ! -e node_modules/geo-tz/package.json ]];then
  npm install --prefix "$PWD" --ignore-scripts --save-exact --no-audit --no-fund geo-tz@8.1.11
fi
NODE_PATH="$PWD/node_modules" node "$src/offsets.cjs" > offsets.csv
shasum -a 256 kg.bin stations.csv dev.parquet offsets.csv >inputs.sha256
