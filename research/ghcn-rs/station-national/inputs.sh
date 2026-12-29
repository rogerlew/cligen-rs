#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
{
 echo filename,digest
 {
 shasum -a256 station-records.csv sites.csv edges.csv dev_ids noaa.txt factors.parquet dem/topography solar/donors.parquet prism/grid.parquet tail.parquet grid/*.parquet
 awk -F, 'NR>1{print "screen/"$2"/panels.parquet"}' edges.csv|sort -u|xargs shasum -a256
 (cd "$src/..";shasum -a256 station-national/*.{sql,rs,sh,patch,sha256} station-reconstruction/{*.sh,*.mjs,kernels.sha256} temperature-terrain.sh Cargo.lock Cargo.toml)
 } |awk '{print $2","$1}'
} > inputs.csv
duckdb -list -bail <<'SQL'
SELECT if(count(*)=912 AND count(DISTINCT cell)=912 AND countif(digest=sha256 AND hours=262992
 AND first_hour_since_1980=140256 AND accumulation_shift=1)=912,'pass',error('grid digest')) AS grid
 FROM read_json_auto('grid/*.json') JOIN 'inputs.csv' i ON i.filename='grid/'||cell||'.parquet';
SELECT if(count(*)=184 AND count(DISTINCT station)=184 AND sum(len(lo))=2016272,'pass',error('PRISM')) AS prism
 FROM 'prism/grid.parquet' JOIN (SELECT station FROM 'tail.parquet') USING(station);
SELECT if(count(*)=119 AND countif(n>0)=103 AND sum(n)=18387009,'pass',error('radiation cache')) AS solar
 FROM (SELECT filename,count(watts) n FROM 'sun/packed/*.parquet' GROUP BY filename);
SQL
