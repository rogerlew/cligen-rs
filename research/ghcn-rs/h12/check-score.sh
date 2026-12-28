#!/bin/bash
# A synthetic one-point advantage on short gaps must affect the
# all-hours contrast in proportion to each station's short-hour share.
set -euo pipefail
h=$PWD/research/ghcn-rs/h12
a=$PWD/docs/work-packages/20261228-h12/artifacts
[[ $# = 2 && $1 = /* && $2 = /* ]] || exit 2
mkdir "$2"
cd "$2"
sed -e '/^CREATE TEMP TABLE predictions AS/,/^CREATE TEMP TABLE runs AS/{ /^CREATE TEMP TABLE runs AS/!d; }' \
    -e '/^CREATE TEMP TABLE routes AS/,$d' -e "s|@A@|$a|g;s|@S@|$1|g" "$h/blind.sql" > sim.sql
cat >> sim.sql <<'SQL'
CREATE TEMP TABLE predictions AS
WITH choices AS (
 SELECT station,idx,arm,method,
 CASE method WHEN 6 THEN false WHEN 9 THEN true WHEN 10 THEN role='test' AND arm='HV14'
 WHEN 11 THEN role='test' WHEN 12 THEN short OR (role='test' AND arm='HV14') END use9
 FROM runs JOIN sites USING(station) CROSS JOIN (VALUES('HV13'),('HV14')) k(arm) CROSS JOIN (VALUES(6),(9),(10),(11),(12)) m(method)
)
SELECT station,idx,arm,method,IF(use9,55.,56.) AS rh,IF(use9,3.,4.) AS td FROM choices;
CREATE TEMP TABLE actual AS SELECT station,element,idx,IF(element='relative_humidity',55.,3.) AS actual FROM expected;
SQL
cat sim.sql "$h/score.sql" |duckdb -no-agent -batch -bail -csv :memory:
duckdb -no-agent -batch -bail -csv :memory: <<'SQL'
SELECT IF(count(*)=2 AND bool_and(delta<0 AND wins>0 AND ties+ wins=48 AND h12>0 AND baseline=1),
'ok',error('unexpected short-gap contrast')) FROM 'summary.csv' WHERE cohort='outage' AND metric IN ('rh','td') AND control=10;
SELECT IF(count(*)=2 AND bool_and(hours=3365 AND short_hours=hours AND pooled=0 AND station_mae=0),
'ok',error('short-gap routing')) FROM 'duration.csv' WHERE cohort='outage' AND metric IN ('rh','td')
 AND method=12 AND kind='position' AND band='short';
SQL
