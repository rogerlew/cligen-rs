#!/bin/bash
set -euo pipefail
export PATH="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
src=$(cd "$(dirname "$0")" && pwd)
all=$(cd "$1" && pwd)
root=$(cd "$2" && pwd)
group=$3
case $group in
 dense) n=11; s=546; d=542; lo=280; hi=1096;;
 high) n=37; s=1814; d=1798; lo=250; hi=279;;
 middle) n=39; s=1966; d=1957; lo=225; hi=249;;
 low) n=42; s=1830; d=1825; lo=200; hi=224;;
 sparse) n=40; s=1485; d=1476; lo=0; hi=199;;
 *) exit 2;;
esac
node "$src/prepare.mjs" "$root"
cd "$root"
mkdir -p data/bundle
duckdb -no-agent -csv -bail :memory: <<SQL
SET threads=1;
CREATE TEMP TABLE selected AS SELECT station FROM '$all/masked.parquet'
 GROUP BY station HAVING count(wind_ms) BETWEEN $lo AND $hi;
CREATE TEMP TABLE k AS FROM '$all/keys.csv' JOIN selected USING(station);
SELECT IF(count(*)=$s AND countif(direction)=$d AND count(DISTINCT station)=$n,'ok',error('cases')) FROM k;
COPY (FROM k ORDER BY station,date) TO 'data/keys.csv' (HEADER);
COPY (FROM '$all/truth.parquet' JOIN selected USING(station) ORDER BY station,date) TO 'data/truth.parquet' (FORMAT PARQUET,COMPRESSION ZSTD);
COPY (FROM '$all/native.parquet' JOIN selected USING(station) ORDER BY station,date) TO 'data/native.parquet' (FORMAT PARQUET,COMPRESSION ZSTD);
COPY (FROM '$all/masked.parquet' JOIN selected USING(station) ORDER BY station,date) TO 'data/masked.parquet' (FORMAT PARQUET,COMPRESSION ZSTD);
COPY (FROM '$all/sites.csv' JOIN selected USING(station) ORDER BY station) TO 'data/sites.csv' (HEADER);
COPY (FROM '$all/counts.csv' JOIN selected USING(station) ORDER BY station) TO 'data/counts.csv' (HEADER);
SQL
tail -n+2 data/counts.csv|while IFS=, read -r id rest;do cp -R "$all/bundle/$id" data/bundle/;done
half=$((n/2))
median="times[$half]"
if (( n%2 == 0 ));then median="(times[$((half-1))]+times[$half])/2";fi
p95=$(((n*95+99)/100-1))
sed -i '' -e "s|station_median_ms:times\[84\]|station_median_ms:$median|;s|station_p95_ms:times\[160\]|station_p95_ms:times[$p95]|" coordinator.mjs
sed -i '' "s/169/$n/g;s/7641/$s/g;s/7598/$d/g" coordinator.mjs gate.mjs scorer.mjs score.sql synthetic.mjs test.mjs
node test.mjs
node synthetic.mjs
cd data
shasum -a256 keys.csv masked.parquet truth.parquet native.parquet sites.csv counts.csv >../fixture.sha256
sed -e "/^-- @BEGIN@/,/^-- @END@/c\\
CREATE TEMP TABLE predictions AS FROM 'native.parquet';
" -e "s|@FILE@|native.json|" ../score.sql|duckdb -no-agent -csv -bail :memory: >/dev/null
