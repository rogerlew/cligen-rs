#!/bin/bash
set -euo pipefail
sql=${2:-$PWD/$(dirname "$0")/score.sql}
cd "$1"
{
  echo "CREATE VIEW native_source AS FROM 'native.parquet';"
  sed -e '/^-- External/,/^CREATE TEMP TABLE scored AS/c\
CREATE TEMP TABLE predictions AS FROM native_source;\
CREATE TEMP TABLE scored AS
' -e 's|@FILE@|native.json|' "$sql"
} |duckdb -no-agent -csv -batch -bail :memory:
