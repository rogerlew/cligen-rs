#!/bin/bash
# Run from a complete build stage. Also check an existing destination before reuse.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
db=$1
art=$2
duckdb -readonly -list "$db" < "$src/check.sql" | tee checks.txt
cmp checks.txt "$art/checks.txt"
duckdb -readonly -list "$db" < "$src/reports.sql"
duckdb -readonly -list "$db" < "$src/solar-audit.sql"
for name in hourly coverage origins summary controls light;do cmp "$art/$name.csv" "reports/$name.csv";done
duckdb -readonly -list "$db" <<'SQL'
.bail on
SELECT if(count(*)=652 AND countif(station IS NULL OR s.name IS DISTINCT FROM r.name)=0 AND
 (SELECT count(*) FROM grades)=4 AND (SELECT count(*) FROM methods)=23 AND (SELECT count(*) FROM diagnostics)=18
 AND (SELECT count(*) FROM (FROM predictors EXCEPT ALL FROM 'predictors.csv'))=0 AND
 (SELECT count(*) FROM (FROM 'predictors.csv' EXCEPT ALL FROM predictors))=0,'pass',error('metadata')) AS metadata
 FROM stations s JOIN 'base/roster.parquet' r ON r.id=s.station;
SQL
