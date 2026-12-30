#!/bin/bash
# The alignment veto must see the uncorrected hourly measurements.
set -euo pipefail
cd rain
v3=$g/station-climate
v4=$g/station-rain-rebuild
sql() { duckdb -bail -list :memory:; }
case $1 in
 controls)
    mkdir -p baseline

    cp "$data/ghcn.exceptions/excluded.csv" .
    sed -n '/^COPY (SELECT station,s.lo/,/TO .edges.csv/p' "$v3/preflight.sql" |
        duckdb -bail -list -readonly weather/roster.duckdb
    sql <<'SQL'
COPY (SELECT station,year,path,sha256 FROM 'weather/reports.csv' JOIN 'sites.csv' USING(station)
 WHERE year BETWEEN year(timestamp '1980-01-01'+lo*interval 1 hour)
 AND year(timestamp '1980-01-01'+hi*interval 1 hour) ORDER BY 1,2) TO 'files.csv' (HEADER);
SQL
    sed -e '/^ATTACH /d' -e "s|FROM d.monthly|FROM 'weather/daily/monthly-*.parquet'|" "$v3/daily.sql" | sql
    { echo "SET threads=4; SET memory_limit='5GB'; CREATE TEMP TABLE sites AS FROM 'sites.csv'; CREATE TEMP TABLE tail AS FROM '../artifacts/extremes.csv';"
      sed -n '/^CREATE TEMP TABLE visible AS/,$p' "$v3/controls.sql"; } | sql
    mv alignment.parquet control.parquet baseline/
    cmp ids "$data/ghcn.obstime/ids"
    sed -n '/^CREATE TEMP TABLE reports AS/,/^SQL$/{ /^SQL$/!p; }' "$v3/clock.sh" | sql
    mv ids unaligned.parquet baseline/
    sql < "$v4/budgets.sql" ;;
 extract) mkdir extract; extract ;;
 ingest)
    mkdir ingested
    prepare
    sql < "$v4/controls.sql"
    cmp ids "$data/ghcn.obstime/ids" ;;
 model)
    mkdir trace rain
    archive-rain >fits.csv
    sql < "$v4/clock-check.sql"
    { echo station,hr,duration,reported_tenths,applied_tenths; cat trace/*.csv; } >blocks.csv ;;
 *) exit 1 ;;
esac
