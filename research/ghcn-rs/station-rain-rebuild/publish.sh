#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH
cd docs/work-packages/20261230-ghcn-rain-rebuild/raw
db=output/build.duckdb
test -s "$db" && test ! -e output/climate.duckdb
duckdb -readonly -list "$db" < "$src/check.sql"
(cd output;shasum -a256 build.duckdb |sed 's/build.duckdb$/climate.duckdb/' >climate.duckdb.sha256)
mv "$db" output/climate.duckdb
