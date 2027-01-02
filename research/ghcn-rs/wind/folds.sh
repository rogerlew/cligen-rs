#!/bin/bash
set -euo pipefail
while read -r fold; do
 dir=fold/$fold/inputs
 mkdir -p "$dir"
 cp -R cache "$dir/"
 duckdb -no-agent -bail -readonly wind.duckdb <<SQL
SET threads=4;
COPY (SELECT station,first_hr,last_hr,if('$fold' IN ('G',site_fold,basin_fold),1,0) AS target
 FROM sites ORDER BY station) TO '$dir/roles' (HEADER false,DELIMITER ' ');
COPY (SELECT station,hr,speed,bearing FROM truth JOIN sites USING(station)
 ANTI JOIN (SELECT * FROM hidden WHERE '$fold'='G') USING(station,hr)
 WHERE '$fold' NOT IN (site_fold,basin_fold) ORDER BY station,hr)
 TO '$dir/training.parquet' (FORMAT PARQUET,COMPRESSION ZSTD);
SQL
done <folds
shasum -a256 fold/*/inputs/{roles,training.parquet} cache/* > inputs.sha256
