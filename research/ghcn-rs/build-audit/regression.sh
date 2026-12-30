#!/bin/bash
# Disposable copies of the sizing sample test ordering, mutation and duplicate keys.
set -euo pipefail
src=$(dirname "$0")
mkdir "$1"
db=$1/test.duckdb
duckdb -bail "$db" <<SQL
CREATE TABLE hourly AS FROM '$2/ghcn.parquet' ORDER BY station DESC,utc_start DESC;
CREATE TABLE stations AS SELECT DISTINCT station FROM hourly;
CREATE TABLE blocks AS SELECT * FROM (values (1,NULL),(2,3),(2,3)) t(a,b);
SQL
node "$src/hourly.mjs" "$db" "$1/reverse.csv"
{ head -1 "$3/ghcn.csv"; grep -E '^(USW00094814|USW00094908),' "$3/ghcn.csv"; } | cmp - "$1/reverse.csv"
node "$src/tables.mjs" "$db" "$1/before.json"
duckdb -bail "$db" <<SQL
UPDATE hourly SET obs_temp_c=coalesce(obs_temp_c,0)+1 WHERE rowid=0;
INSERT INTO blocks VALUES (2,3);
SQL
node "$src/hourly.mjs" "$db" "$1/changed.csv"
node "$src/tables.mjs" "$db" "$1/after.json"
test "$({ diff "$1/reverse.csv" "$1/changed.csv" || test $? = 1; } | grep -c '^< ')" = 1
test "$(jq -r '.[]|select(.name=="blocks")|.parts[0].sha256' "$1/before.json")" != \
     "$(jq -r '.[]|select(.name=="blocks")|.parts[0].sha256' "$1/after.json")"
duckdb -bail "$db" 'INSERT INTO hourly SELECT * FROM hourly LIMIT 1'
if node "$src/hourly.mjs" "$db" "$1/invalid.csv" 2>"$1/invalid.log";then exit 1;fi
grep -q 'hour axis' "$1/invalid.log"
echo "Ordering, one changed value, duplicate row and duplicate UTC key checks passed."
