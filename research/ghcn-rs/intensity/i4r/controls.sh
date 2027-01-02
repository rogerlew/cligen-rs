#!/bin/bash
set -euo pipefail
bin=$1
stage=$2
sql=$(cd "$(dirname "$0")/../i4" && pwd)/withdraw.sql
cd "$3"
for variant in no_local no_pressure flat; do
  mkdir "$variant"
  ln -s ../neighbors.parquet "$variant/"
done
# Preserve keys, chronology and source masks in the matched control.
duckdb -bail -csv -c "
SET threads=1;
COPY (SELECT * REPLACE (NULL::DOUBLE AS t,NULL::DOUBLE AS td,NULL::DOUBLE AS vpd,
  NULL::DOUBLE AS dt1,NULL::DOUBLE AS dtd1,NULL::DOUBLE AS dvpd1,
  NULL::DOUBLE AS dt3,NULL::DOUBLE AS dtd3,NULL::DOUBLE AS dvpd3,
  NULL::DOUBLE AS peak_t,NULL::DOUBLE AS peak_td,NULL::DOUBLE AS peak_vpd,
  NULL::DOUBLE AS next_t,NULL::DOUBLE AS next_td,NULL::DOUBLE AS next_vpd,
  NULL::DOUBLE AS net_t,NULL::DOUBLE AS net_td,NULL::DOUBLE AS net_vpd)
  FROM 'weather.parquet' ORDER BY key) TO 'no_local/weather.parquet' (FORMAT parquet);
COPY (SELECT * REPLACE (NULL::DOUBLE AS dp1,NULL::DOUBLE AS dp3,
  NULL::DOUBLE AS peak_p,NULL::DOUBLE AS next_p,NULL::DOUBLE AS net_p)
  FROM 'weather.parquet' ORDER BY key) TO 'no_pressure/weather.parquet' (FORMAT parquet);
COPY (SELECT * REPLACE (
  peak_t*0 AS peak_t,peak_td*0 AS peak_td,peak_vpd*0 AS peak_vpd,
  next_t*0 AS next_t,next_td*0 AS next_td,next_vpd*0 AS next_vpd,
  net_t*0 AS net_t,net_td*0 AS net_td,net_vpd*0 AS net_vpd,
  peak_p*0 AS peak_p,next_p*0 AS next_p,net_p*0 AS net_p)
  FROM 'weather.parquet' ORDER BY key) TO 'flat/weather.parquet' (FORMAT parquet);"
for variant in no_local no_pressure flat; do
  "$bin" retrospect "$stage" "$variant"
done
duckdb -bail -csv < "$sql"
ln -s ../rain.parquet flat/
"$bin" compare "$stage" flat
