#!/bin/bash
# Replay the frozen core first. Add post-fit QC without changing the samples.
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../.." && pwd)
packages="$root/docs/work-packages"
pkg="$packages/20261229-snotel-wind"
cache="$pkg/raw"
art="$pkg/artifacts"
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH" LC_ALL=C
guard() { bash "$src/temperature-guard.sh" "$@"; }
bash "$src/wind.sh"
stage=$(mktemp -d "$cache/review.XXXXXXXX")
trap 'rm -r "$stage"' EXIT
cd "$stage"
mkdir reports
ln -s "$packages/20261229-snotel/raw" base
guard duckdb -list preflight.duckdb < "$src/screen-input.sql"
shasum -a256 -c "$packages/20261229-snotel-screen/artifacts/source.sha256"
db="$cache/wind.duckdb"
cp "$db" reviewed.duckdb
chmod 600 reviewed.duckdb
present=$(duckdb -readonly -list -noheader reviewed.duckdb "SELECT count(*) FROM duckdb_tables() WHERE table_name='wind_review'")
if [[ "$present" == 1 ]];then
 guard duckdb -readonly -list reviewed.duckdb < "$src/wind-review-signature.sql" | cmp - "$art/review/signature.csv"
 duckdb reviewed.duckdb "DROP VIEW reviewed_hours; DROP TABLE wind_review; DROP TABLE wind_review_reasons;"
fi
guard duckdb -list reviewed.duckdb < "$src/wind-review.sql"
shasum -a256 -c "$art/review/inputs.sha256"
shasum -a256 -c maxima.sha256 >/dev/null
guard duckdb -readonly -list reviewed.duckdb < "$src/wind-signature.sql" | cmp - "$art/database.csv"
guard duckdb -readonly -list reviewed.duckdb < "$src/wind-review-signature.sql" > reports/signature.csv
for file in "$art/review/"*.csv;do cmp "$file" "reports/${file##*/}";done
if [[ "$present" == 0 ]];then
 chmod 400 reviewed.duckdb
 mv reviewed.duckdb "$db"
fi
echo "Reviewed hours, warnings and unchanged samples verified."
