#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH
cd docs/work-packages/20261230-ghcn-rain-partial/raw/"$1"
mkdir -p ../../artifacts
sed "s/@SET@/$1/g" "$src/report.sql" | duckdb -bail -list :memory:
if [[ "$1" == midnight ]];then
 rm -f ../../artifacts/midnight-ratios.csv
 duckdb -bail -list :memory: <<'SQL'
SELECT IF(count(*)=67535 AND bool_and(a.actual=b.actual AND a.peak=b.peak AND a.dates=b.dates
 AND a.depth=b.depth AND b.midnight),'ok',error('changed midnight targets'))
 FROM '../validation/scores/*.parquet' a JOIN 'scores/*.parquet' b USING(station,start,gap,model)
 WHERE a.midnight AND a.model='F0';
SQL
fi
if [[ "$1" == validation ]];then
 duckdb -bail -list :memory: < "$src/sensitivity.sql"
fi
