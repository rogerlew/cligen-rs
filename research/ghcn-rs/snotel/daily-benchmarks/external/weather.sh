#!/bin/bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
pk=$(cd "$here/../../../../../docs/work-packages" && pwd)
export LC_ALL=C
for m in temperature wind humidity p345 solar; do
 pkg=$pk/20261229-snotel-$m
 (cd "$pkg/raw"
 shasum -a256 grid/*.json | shasum -a256 | cmp - "$pkg/artifacts/grid.sha256"
 jq -r 'select(.first_utc=="1996-01-01T00:00Z")|.sha256+"  grid/"+.cell+".parquet"' grid/*.json > "$OLDPWD/$m-grid"
 test "$(wc -l < "$OLDPWD/$m-grid")" -eq 404
 shasum -a256 -c "$OLDPWD/$m-grid" >/dev/null)
done
ln -s "$pk/20261229-snotel-humidity/raw/grid" humidity
ln -s "$pk/20261229-snotel-p345/raw/grid" rain
duckdb -no-agent -list :memory: < "$here/weather.sql"
