#!/bin/bash
set -euo pipefail
src=$1
dest=$2
group=$3
case $group in
  continental) n=20; d=769; test=NOT; median='(times[9]+times[10])/2'; p95=18; workers=10;;
  other) n=7; d=239; test=''; median='times[3]'; p95=6; workers=7;;
  *) exit 1;;
esac
sites=$PWD/docs/work-packages/20261228-ghcnh-imputation/artifacts/regional-sites.csv
mkdir -p "$dest/data/bundle"
bash "$(dirname "$0")/prepare.sh" "$dest" classify
cd "$dest"
duckdb -no-agent -csv -bail -batch :memory: <<SQL
SET threads=1;
CREATE TEMP TABLE s AS SELECT station FROM '$sites'
WHERE $test (state IN ('AK','HI') OR station='USW00004223');
CREATE TEMP TABLE k AS FROM '$src/keys.csv' JOIN s USING(station);
SELECT IF(count(*)=$d AND count(DISTINCT station)=$n,'ok',error('sites')) AS cases FROM k;
COPY (FROM k ORDER BY station,date) TO 'data/keys.csv' (HEADER);
COPY (FROM '$src/truth.parquet' JOIN s USING(station) ORDER BY station,date) TO 'data/truth.parquet' (format parquet,compression zstd);
COPY (FROM '$src/native.parquet' JOIN s USING(station) ORDER BY station,date) TO 'data/native.parquet' (format parquet,compression zstd);
COPY (FROM '$src/masked.parquet' JOIN s USING(station) ORDER BY station,date) TO 'data/masked.parquet' (format parquet,compression zstd);
COPY (FROM '$src/counts.csv' JOIN s USING(station) ORDER BY station) TO 'data/counts.csv' (HEADER);
SQL
tail -n+2 data/counts.csv | while IFS=, read -r id days; do cp -R "$src/bundle/$id" data/bundle/; done
sed -i '' -e "s/===27/===$n/g;s/sites:27,days:1008,workers:10/sites:$n,days:$d,workers:$workers/;s|station_median_ms:times\[13\]|station_median_ms:$median|;s/station_p95_ms:times\[25\]/station_p95_ms:times[$p95]/" coordinator.mjs
sed -i '' "s/===27/===$n/g;s/===1008/===$d/g" gate.mjs
sed -i '' "s/length,27/length,$n/g" scorer.mjs
sed -i '' "s/=27/=$n/g;s/=1008/=$d/g" score.sql
sed -i '' "s/sites:27,days:1008/sites:$n,days:$d/g" synthetic.mjs
node synthetic.mjs
