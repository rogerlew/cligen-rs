#!/bin/bash
# Constant answers and a one-unit H6 error make the transition slope
# directly observable. Exercise the scorer without any private labels.
set -euo pipefail
h=$PWD/research/ghcn-rs/h13
a=$PWD/docs/work-packages/20261228-h13/artifacts
[[ $# = 2 && $1 = /* && $2 = /* ]] || exit 2
mkdir "$2"
cd "$2"
sed -e '/^CREATE TEMP TABLE predictions AS/,/^CREATE TEMP TABLE runs AS/{ /^CREATE TEMP TABLE runs AS/!d; }' \
    -e '/^CREATE TEMP TABLE routes AS/,/^CREATE TEMP TABLE weights AS/{ /^CREATE TEMP TABLE weights AS/!d; }' \
    -e '/^CREATE TEMP TABLE hybrid AS/,$d' -e "s|@A@|$a|g;s|@S@|$1|g" "$h/blind.sql" > sim.sql
cat >> sim.sql <<'SQL'
CREATE TEMP TABLE predictions AS
WITH choices AS (
 SELECT station,idx,arm,method,
 CASE method WHEN 6 THEN 1 WHEN 9 THEN 0 WHEN 10 THEN IF(role='test' AND arm='HV14',0,1)
 WHEN 11 THEN IF(role='test',0,1) WHEN 12 THEN IF(span BETWEEN 1 AND 6 OR (role='test' AND arm='HV14'),0,1)
 WHEN 13 THEN 1-wt END AS e
 FROM weights JOIN sites USING(station) CROSS JOIN (VALUES(6),(9),(10),(11),(12),(13)) m(method)
)
SELECT station,idx,arm,method,55.+e AS rh,3.+e AS td FROM choices;
CREATE TEMP TABLE actual AS SELECT station,element,idx,IF(element='relative_humidity',55.,3.) AS actual FROM expected;
SQL
cat sim.sql "$h/score.sql" |duckdb -no-agent -batch -bail -csv :memory:
duckdb -no-agent -batch -bail -csv :memory: <<'SQL'
SELECT IF(count(*)=2 AND bool_and(delta<0 AND wins>0 AND wins+ties=18 AND h13>0 AND baseline=1),
'ok',error('synthetic contrast')) FROM 'summary.csv' WHERE cohort='primary' AND metric IN ('rh','td') AND control=10;
SELECT IF(count(*)=96 AND bool_and(CASE WHEN zone='transition' AND method=13 THEN
 station_mae BETWEEN 0.15625 AND 0.34375 AND observed_p95=0 AND predicted_p95=0.34375
 WHEN zone='transition' OR method=13 THEN station_mae=0 ELSE true END),
'ok',error('synthetic continuity')) FROM 'continuity.csv';
SQL
