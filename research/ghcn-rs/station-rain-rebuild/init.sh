#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
pk=$(cd "$src/../../../docs/work-packages" && pwd)
export PATH=$pk/20261226-ghcn/raw/hourly/national/bin:$PATH
raw=$pk/20261230-ghcn-rain-rebuild/raw
mkdir -p "$raw"/{cache,transport,rain,output,i7,extract,ingested,trace,code/src/bin}
cd "$raw"
ln -sfn "$pk/20261230-ghcn-multivariate/raw" weather
ln -sfn "$pk/20261230-ghcn-climate/raw" baseline
ln -sfn baseline/weather.duckdb weather.duckdb
ln -sfn baseline/factors.parquet factors.parquet
ln -sfn baseline/daily.duckdb daily.duckdb
duckdb -list -bail -readonly weather.duckdb < "$src/../station-climate/preflight.sql"
cmp sites.csv baseline/sites.csv
cmp edges.csv baseline/edges.csv
duckdb -list -bail -readonly baseline/output/climate.duckdb <<'SQL'
SELECT IF(count(*)=1 AND bool_and(inputs_sha256='d2a228494531d9505b37b83b9cd0b59ef115f537df164422c94293e204192c1f'),'ok',error('baseline')) FROM identity;
COPY (SELECT station,year,path,sha256 FROM 'weather/reports.csv' JOIN 'sites.csv' USING(station)
 WHERE year BETWEEN year(timestamp '1980-01-01'+lo*interval 1 hour)
 AND year(timestamp '1980-01-01'+hi*interval 1 hour) ORDER BY 1,2) TO 'files.csv' (HEADER);
SQL
sed '/^\[\[bin\]\]/,$d' weather/code/Cargo.toml > code/Cargo.toml
cp weather/code/Cargo.lock code/
