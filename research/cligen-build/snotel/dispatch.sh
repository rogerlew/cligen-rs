#!/bin/bash
# This script runs inside one private, network-disabled attempt.
set -euo pipefail
export LC_ALL=C POLARS_MAX_THREADS=1 RAYON_NUM_THREADS=${CLIGEN_RAYON_WORKERS:-10}
echo "stage=$3 rayon=$RAYON_NUM_THREADS polars=$POLARS_MAX_THREADS" >&2
kit=$1 data=$2 sn=$1/snotel c=$1/snotel/climate checks=$1/checks
export B4_DUCKDB=$kit/tools/duckdb
export PATH="$kit/adapter:$kit/tools:/usr/bin:/bin:/usr/sbin:/sbin"
export HOME=$PWD/temp TMPDIR=$PWD/temp
mkdir -p base/weather rain solar wind humidity reports
for dir in parquet partial;do
 ln -s "$data/snotel.primary/$dir" base/
 ln -s "$data/snotel.supplement/$dir" base/weather/
done
ln -s "$data/snotel.catalog/"{roster.parquet,sensors.parquet,queue} base/
ln -s "$data/snotel.catalog/weather/queue" base/weather/
ln -s "$data/snotel.thermal/"{grid,prism} "$data/snotel.forcing/"{cache,dew} "$data/common.climate/"{kg.bin,factors.csv} .
ln -s "$data/snotel.precip/"{grid,prism} rain/
ln -s "$data/snotel.precip/prism/precip.parquet" rain/
case "$3" in
 screen)
   duckdb -list -bail preflight.duckdb < "$sn/screen-input.sql"
   shasum -a256 -c "$checks/source.sha256"
   cp preflight.duckdb screening.duckdb
   ghcn-snotel screen
   duckdb -list -bail screening.duckdb < "$sn/screen-db.sql"
   duckdb -list -bail screening.duckdb < "$sn/screen-check.sql"
   # Recreate only the panel and deterministic reservation label used by S8.
   duckdb -list -bail preflight.duckdb < "$sn/precip-input.sql"
   sed '/^CREATE TABLE blocks AS/,$d' "$sn/precip-db.sql" |duckdb -list -bail cohort.duckdb
   duckdb -list -bail :memory: < "$sn/thermal-validation-input.sql"
   duckdb -list -bail :memory: < "$c/pre.sql"
   shasum -a256 -c "$checks/panel.sha256" "$checks/counts.sha256"
   test ! -e screening.duckdb.wal
   test ! -e preflight.duckdb.wal
   ;;
 project) snotel-climate project ;;
 temperature)
   ln -s observed masked
   snotel-climate temperature-fill
   snotel-climate temperature-predict
   s8 predict ;;
 panel)
   for sql in inputs factors constraints;do duckdb -list -bail :memory: < "$c/$sql.sql";done ;;
 precipitation)
   cd rain
   ln -s ../stations.parquet features.parquet
   ln -s ../stations.parquet sites.parquet
   { echo "CREATE TEMP VIEW roster AS FROM 'sites.parquet';"
     sed -n '/^SELECT if(count(\*)=508/,$p' "$sn/validation-input.sql"
   } |duckdb -list -bail :memory:
   snotel-climate release-rain ;;
 humidity|solar|wind)
   cd "$3"
   mkdir reports
   ln -s ../panel.parquet stations.parquet
   ln -s "../cache/$3" grid
   case "$3" in
    solar) echo '3 5' >reports/policy.txt; solar fill ;;
    wind) echo '2 4 2' >reports/policy.txt; wind-policy fill ;;
    humidity)
      ln -s ../grid airgrid
      ln -s ../dew prism
      humidity fill ;;
   esac ;;
 archive) source "$kit/adapter/archive.sh" ;;
 *) exit 1 ;;
esac
