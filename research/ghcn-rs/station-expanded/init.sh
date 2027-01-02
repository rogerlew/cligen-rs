#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
pk=$PWD/docs/work-packages
export PATH=$pk/20261226-ghcn/raw/hourly/national/bin:$PATH
raw=$pk/20261230-ghcn-multivariate/raw
mkdir -p "$raw"/{era,prism,grid,solar,sun/packed,output}
cd "$raw"
ln -sfn "$pk/20261229-station-national/raw" national
ln -sfn "$pk/20261230-ghcn-rain-grading/raw" grading
for key in screen national.duckdb dev_ids hourly noaa.txt;do ln -sfn national/$key .;done
ln -sfn ../national/era/node_modules era/node_modules
ln -sfn ../national/solar/donors.parquet solar/donors.parquet
sed 's/CREATE TABLE stations/CREATE OR REPLACE TABLE stations/' "$src/roster.sql" |duckdb -list -bail roster.duckdb
sed '/^SELECT if(count(\*)=202/,$d' "$src/../station-national/graph.sql" |duckdb -list -bail :memory:
{ sed '/^CREATE TEMP TABLE totals/,$d' "$src/../station-national/preflight.sql"
cat <<'SQL'
COPY (SELECT station,element,span_hours-gaps AS n FROM expected ORDER BY 1,2) TO 'expected.csv' (HEADER);
SELECT element,countif(span_hours-gaps>0),sum(span_hours-gaps) FROM expected GROUP BY 1;
SQL
} | duckdb -list -bail :memory:
printf '9122a805f205c25a864333924243a78e15d94eefbd77974e79cb7695a9b3fb20  sites.csv\n'|shasum -a256 -c -
