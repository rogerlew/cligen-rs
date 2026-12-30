#!/bin/bash
# Keep at most one copy of each verified output batch when space is tight.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH LC_ALL=C
cd docs/work-packages/20261230-ghcn-multivariate/raw
db=output/build.duckdb
dest=output/weather.duckdb
if [[ -f "$dest" ]];then duckdb -readonly -list -bail "$dest" < "$src/verify.sql";duckdb -readonly -list -bail "$dest" < "$src/temple.sql";duckdb -readonly -list -bail "$dest" < "$src/sensors.sql";exit;fi
mkdir -p parts
tail -n +2 sites.csv | cut -d, -f1 |split -l 20 - parts/group-
if [[ ! -e "$db" ]];then
 cp "$src/sensor-review.csv" sensor-review.csv
 {
  echo filename,digest
  {
   shasum -a256 sites.csv expected.csv spans.parquet station-records.csv edges.csv dev_ids noaa.txt dem/topography solar/donors.parquet prism/grid.{parquet,json} tail.{parquet,json} grid/*.parquet vectors/*/*.parquet
   awk -F, 'NR>1&&$7!="precipitation"{print "screen/"$2"/panels.parquet"}' edges.csv|sort -u|xargs shasum -a256
   (cd "$src/..";shasum -a256 station-expanded/*.{sql,rs,sh,mjs,csv} station-national/*.{sql,rs,sh,patch,sha256} station-reconstruction/{*.sh,kernels.sha256} temperature-terrain.sh Cargo.lock Cargo.toml)
  }|awk '{print $2","$1}'
 } > inputs.csv
 { echo "SET threads=6; SET memory_limit='4GB';"; cat "$src/catalog.sql"; } |duckdb -list -bail output/catalog.duckdb
 mv output/catalog.duckdb "$db"
fi
for f in parts/group-??;do
 a=$(head -1 "$f")
 b=$(tail -1 "$f")
 count=$(duckdb -readonly -list -noheader -bail "$db" -c "SELECT count(*) FROM information_schema.tables WHERE table_name='hourly'")
 if [[ $count == 1 ]];then
  count=$(duckdb -readonly -list -noheader -bail "$db" -c "SELECT count(*) FROM hourly WHERE station='$a'")
 fi
 if [[ $count == 0 ]];then
  {
   echo "SET memory_limit='3GB'; SET threads=5; BEGIN;"
   sed "s/@first@/$a/g;s/@last@/$b/g" "$src/batch.sql"
   echo 'COMMIT; CHECKPOINT;'
  } |duckdb -list -bail "$db"
 fi
 duckdb -readonly -bail -list "$db" -c "SELECT IF(count(*)=$(wc -l < "$f") AND bool_and(span_hours=n AND span_hours=slots),'ok',error('incomplete batch'))
 FROM stations JOIN (SELECT station,count(*) n FROM hourly WHERE station BETWEEN '$a' AND '$b' GROUP BY station) USING(station)
 JOIN (SELECT station,sum(hours_in_span) slots FROM daily WHERE station BETWEEN '$a' AND '$b' GROUP BY station) USING(station);"
 if [[ ${PRUNE_OUTPUTS:-0} == 1 ]];then
  while read -r id;do rm -f "thermal/$id.parquet" "wind/$id.parquet" "energy/$id.parquet";done < "$f"
 fi
 echo "$a $b stored"
done
duckdb -readonly -list -bail "$db" < "$src/verify.sql"
duckdb -readonly -list -bail "$db" < "$src/temple.sql"
duckdb -readonly -list -bail "$db" < "$src/sensors.sql"
mv "$db" "$dest"
(cd output;shasum -a256 weather.duckdb >weather.duckdb.sha256)
