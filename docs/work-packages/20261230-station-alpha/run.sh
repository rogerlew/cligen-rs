#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
input=../20261230-ghcn-rain-rebuild/raw
mkdir -p raw artifacts
sed -En 's@  (hourly|reference)/dev/@  \1/@p' ../20261229-hourly-peaks-i2/artifacts/paired.sha256 > raw/dev.sha256
test "$(wc -l < raw/dev.sha256)" -eq 236
manifest="$PWD/raw/dev.sha256"
(cd "$input/i7/stage" && shasum -a256 -c --quiet "$manifest")
(cd "$input/output" && shasum -a256 -c --quiet climate.duckdb.sha256)
duckdb -readonly "$input/output/climate.duckdb" < probe.sql
cat artifacts/{events,days}.csv
