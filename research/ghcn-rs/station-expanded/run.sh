#!/bin/bash
# Raw weather inputs must be complete before starting this step.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export POLARS_MAX_THREADS=1 RAYON_NUM_THREADS=${RAYON_NUM_THREADS:-8}
export PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH
exe=$PWD/target/ghcn-rs/release/ghcn-expanded
cd docs/work-packages/20261230-ghcn-multivariate/raw
shasum -a 256 -c --quiet cells.sha
for f in prism/grid tail;do
 echo "$(jq -r .sha256 "$f.json")  $f.parquet" | shasum -a256 -c -
done
duckdb -list -bail :memory: <<'SQL'
SELECT IF(count(*)=1012 AND count(DISTINCT station)=1012 AND bool_and(len(p.lo)=10958 AND list_count(p.lo)=10958 AND list_count(p.hi)=10958 AND list_count(p.dew)=10958 AND list_count(p.ppt)=10958 AND t.lo IS NOT NULL AND t.hi IS NOT NULL),'ok',error('PRISM'))
 FROM 'prism/grid.parquet' p JOIN 'tail.parquet' t USING(station) JOIN 'sites.csv' USING(station) WHERE state NOT IN ('AK','HI');
SELECT IF(count(*)=141 AND countif(n>0)=125 AND sum(n)=21803255,'ok',error('USCRN'))
 FROM (SELECT filename,count(watts) n FROM 'sun/packed/*.parquet' GROUP BY filename);
SELECT IF(count(*)=161220270 AND count(DISTINCT station)=935 AND countif(speed=0)=30277965,'ok',error('wind pairs'))
 FROM 'vectors/*/*.parquet';
SELECT IF(count(*)=1749 AND bool_and(column1=1),'ok',error('terrain')) FROM read_csv('dem/topography',header=false);
SQL
for step in solar wind thermal; do
 echo "$step"
 time "$exe" "$step"
done
