#!/bin/bash
set -euo pipefail
cd weather
cmp "$data/common.climate/factors.csv" "$g/intensity/factors.csv"
duckdb -list -bail :memory: < "$src/intake.sql"
ghcn-intensity . --lookup-only
duckdb -list -bail :memory: -c "SET threads=1; CREATE TEMP TABLE sites AS FROM 'lookup.csv'; COPY (FROM sites ORDER BY station) TO 'factors.parquet' (FORMAT PARQUET, COMPRESSION ZSTD);"
