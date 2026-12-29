#!/bin/bash
# Repository root, using only national station metadata and existing I0 files.
set -euo pipefail
export LC_ALL=C
pkg=$PWD/docs/work-packages
pilot=$pkg/20261229-station-pilot
national=$pkg/20261226-ghcn/raw/hourly/national
i0=$pkg/20261229-hourly-peaks
sql=$PWD/research/ghcn-rs/station-records/pilot.sql
mkdir -p "$pilot/raw"
run=${1:-"$pilot/raw/run-$(date -u +%Y%m%dT%H%M%SZ)-$$"}
mkdir "$run"
cd "$run"
ln -s "$pkg/20261229-station-records/artifacts/station-records.csv" .
ln -s "$i0/raw/dev.parquet" "$i0/raw/factors.parquet" .
grep ' dev.parquet$' "$i0/artifacts/inputs.sha256" | shasum -a 256 -c -
grep ' factors.parquet$' "$i0/artifacts/outputs.sha256" | shasum -a 256 -c -
"$national/bin/duckdb" -csv -bail -readonly "$national/panels.duckdb" < "$sql"
cmp pilot.csv "$pilot/artifacts/pilot.csv"
