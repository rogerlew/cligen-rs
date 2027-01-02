#!/bin/bash
# Inject a known one-point difference without any station answers.
set -euo pipefail
h=$PWD/research/ghcn-rs/h11
a=$PWD/docs/work-packages/20261228-h11/artifacts
[[ $# = 2 && $1 = /* && $2 = /* ]] || exit 2
mkdir "$2"
cd "$2"
sed -e '/^CREATE TEMP TABLE predictions AS/,$d' -e "s|@A@|$a|g;s|@S@|$1|g" -e '/^CREATE TEMP TABLE grid AS/d' "$h/blind.sql" > sim.sql
cat >> sim.sql <<'SQL'
CREATE TEMP TABLE predictions AS SELECT station,idx,arm,method,
  IF(method=6 OR (method=10 AND (role='dev' OR arm='HV13')) OR (method=11 AND role='dev'),56.,55.) AS rh,
  IF(method=6 OR (method=10 AND (role='dev' OR arm='HV13')) OR (method=11 AND role='dev'),4.,3.) AS td
FROM needed JOIN sites USING(station) CROSS JOIN (VALUES('HV13'),('HV14')) k(arm) CROSS JOIN (VALUES(6),(9),(10),(11)) m(method);
CREATE TEMP TABLE actual AS SELECT station,element,idx,IF(element='relative_humidity',55.,3.) AS actual FROM expected;
SQL
cat sim.sql "$h/score.sql" |duckdb -no-agent -batch -bail -csv :memory:
duckdb -no-agent -batch -bail -csv :memory: <<'SQL'
SELECT IF(count(*)=14 AND bool_and(delta=CASE cohort WHEN 'outage' THEN -1
 WHEN 'grid_off' THEN IF(metric='rh',-0.75,round(-43/59,6)) ELSE 0 END
 AND (cohort<>'outage' OR (wins=sites AND lower95=-1 AND upper95=-1))),
 'ok',error('unexpected H11 contrast')) FROM 'summary.csv' WHERE metric IN ('rh','td') AND control=10;
SQL
