#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH LC_ALL=C
cd docs/work-packages/20261230-ghcn-rain-rebuild/raw
db=output/build.duckdb
test ! -e output/climate.duckdb
if [[ ! -e $db ]];then
 { echo station,hr,clock_level,tenths,missing,route,weight,before_mm,after_mm;cat receipts/*.csv; } > windows.csv
 {
 echo filename,digest
 { shasum -a256 sites.csv edges.csv weather.duckdb factors.parquet daily.parquet alignment.parquet control.parquet reported.parquet donors.parquet excluded.csv ../artifacts/clusters.csv ../artifacts/extremes.csv fits.csv windows.csv files.csv blocks.csv ingested/*.parquet extract/*.parquet baseline/alignment.parquet rain/*.parquet i7/{donors.sha256,factors.csv,months.csv,mask.csv} code/src/{*.rs,bin/*.rs} code/Cargo.{toml,lock}
 (cd "$src/..";shasum -a256 station-rain-rebuild/*.{sh,sql,rs} station-climate/preflight.sql station-national/publish.sql snotel/climate/i7/support.sql)
 } |awk '{print $2","$1}'
 } > inputs.csv
 duckdb -list output/catalog.duckdb < "$src/catalog.sql"
 mv output/catalog.duckdb "$db"
fi
mkdir -p groups
tail -n +2 sites.csv|cut -d, -f1|split -l 20 - groups/group-
for f in groups/group-??;do
 a=$(head -1 "$f")
 b=$(tail -1 "$f")
 if [[ $(duckdb -readonly -list -noheader -bail "$db" -c "SELECT count(*) FROM information_schema.tables WHERE table_name='hourly'") == 1 ]] &&
 [[ $(duckdb -readonly -list -noheader -bail "$db" -c "SELECT count(*) FROM daily WHERE station='$a'") != 0 ]];then continue;fi
 {
 sed "s/@first@/$a/g;s/@last@/$b/g" "$src/batch.sql"
 sed -n '87,102p' "$src/../station-national/publish.sql" |sed 's/CREATE TABLE daily AS/CREATE TEMP TABLE days AS/;s/FROM hourly GROUP/FROM batch GROUP/'
 echo 'CREATE TABLE IF NOT EXISTS daily AS FROM days LIMIT 0; INSERT INTO daily FROM days; COMMIT; CHECKPOINT;'
 }|duckdb -list -bail "$db"
 echo "$a $b stored"
done
