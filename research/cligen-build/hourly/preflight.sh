#!/bin/bash
# Regenerate the input roster in a new private directory. Only read B5.
set -euo pipefail
umask 077
export LC_ALL=C
root=$(cd "$(dirname "$0")/../../.." && pwd)
pk=$root/docs/work-packages
prior=$pk/20261231-quantized-parquet
x=$root/research/ghcn-rs/station-explorer
source "$x/release.sh"
db=${DUCKDB:-"$pk/20261226-ghcn/raw/hourly/national/bin/duckdb"}
mkdir "$1"
cd "$1"
ln -s "$g" g.duckdb
ln -s "$s" s.duckdb
for pair in GHCN SNOTEL; do
  if [[ "$pair" = GHCN ]]; then file=g.duckdb; else file=s.duckdb; fi
  sum=$(jq -er --arg net "$pair" '.sources[] | select(.network==$net) | .file_sha256' "$pkg/artifacts/q0.json")
  echo "$sum  $file" | shasum -a 256 -c -
done
echo "ATTACH 'g.duckdb' AS g (READ_ONLY); ATTACH 's.duckdb' AS s (READ_ONLY);" > attach.sql
cat attach.sql "$pkg/artifacts/preflight.sql" "$x/views.sql" "$prior/preflight.sql" |
  "$db" -init /dev/null -bail -list :memory:
for f in axis.csv boundaries.csv schema.csv; do cmp "$f" "$pkg/artifacts/$f"; done
# Readers may display the minimum bearing as -0.0 or 0.0. Compare typed values.
ln -s "$prior/artifacts/counts.csv" pinned.csv
"$db" -init /dev/null -list -bail :memory: <<'SQL'
SELECT if(count(*)=0,'pass',error('native observations')) AS observations FROM (
  (FROM 'counts.csv' EXCEPT ALL FROM 'pinned.csv') UNION ALL
  (FROM 'pinned.csv' EXCEPT ALL FROM 'counts.csv'));
SQL
(cat attach.sql "$x/views.sql"; echo "SET threads=1; COPY (FROM q0_stations ORDER BY network,station) TO 'catalog.json' (FORMAT JSON, ARRAY);") |
  "$db" -init /dev/null -bail -list :memory:
echo "$(jq -er '.assets["catalog.json"].sha256' "$pkg/artifacts/q0.json")  catalog.json" | shasum -a 256 -c -
