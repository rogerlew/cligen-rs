#!/bin/bash
# Reproduce the grade-policy audit without writing to the explorer bundles.
set -euo pipefail
export LC_ALL=C
here=$(cd "$(dirname "$0")" && pwd)
pk=$(dirname "$here")
refresh=$pk/20261231-station-explorer-refresh
db=${DUCKDB:-"$pk/20261226-ghcn/raw/hourly/national/bin/duckdb"}
cd "$refresh"
shasum -a 256 --check "$here/artifacts/pins.sha256"
stage=$(mktemp -d "${TMPDIR:-/tmp}/q3.XXXXXXXX")
trap 'rm -rf "$stage"' EXIT
cd "$stage"
ln -s "$refresh" source
"$db" -init /dev/null -bail -list :memory: < "$here/audit.sql"
for table in channel_totals distribution scope examples sensitivity; do
    cmp "$table.csv" "$here/artifacts/$table.csv"
done
echo "Q3 receipts reproduced byte for byte"
