#!/bin/bash
set -euo pipefail
cd weather
screens=(../screening/screen-*)
[[ ${#screens[@]} == 1 && -d ${screens[0]} ]]
sed -e '/^ATTACH .masked.building/,$d' -e 's|@SCREEN@|screen|g' "$g/sql/build.sql" |duckdb -list -bail :memory:
mv panels.building national.duckdb
eligibility screen daily.csv > cases.csv
{ cat "$src/roster.sql"; sed "s|grading/base.csv|base.csv|" "$g/station-expanded/roster.sql"; } |duckdb -list -bail roster.duckdb
sed '/^SELECT if(count(\*)=202/,$d' "$g/station-national/graph.sql" |duckdb -list -bail :memory:
{ sed '/^CREATE TEMP TABLE totals/,$d' "$g/station-national/preflight.sql"
cat <<'SQL'
COPY (SELECT station,element,span_hours-gaps AS n FROM expected ORDER BY 1,2) TO 'expected.csv' (HEADER);
SELECT if(count(*)=21891,'ok',error('graph')) FROM 'edges.csv';
SELECT if(count(*)=5543,'ok',error('screen')) FROM nat.processed;
SELECT if(countif(eligible AND element='precipitation')=257 AND countif(eligible AND element='temperature')=1517,'ok',error('eligibility')) FROM nat.quality;
SQL
} |duckdb -list -bail :memory:
shasum -a256 -c <<'HASH'
9122a805f205c25a864333924243a78e15d94eefbd77974e79cb7695a9b3fb20  sites.csv
a1ba7dcdc60e799bac59bf972d1c39c88eecc016c7a512be36720a58a8cace5f  expected.csv
HASH
