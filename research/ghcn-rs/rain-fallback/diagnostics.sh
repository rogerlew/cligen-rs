#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
pk=$PWD/docs/work-packages
export PATH=$pk/20261226-ghcn/raw/hourly/national/bin:$PATH
cd "$pk/20261230-ghcn-rain-fallback/raw/$1"
ln -sf "$pk/20261226-ghcn/raw/us-1980-2025.duckdb" daily.duckdb
ln -sf "$pk/20261229-station-records/raw/stations.csv" stations.csv
{
 sed -n '1,2p;4,5p;23,25p;31,/ AS pass FROM scores;/p' "$src/../rain-grading/controls.sql"
 sed "s/@RUN@/$1/g" "$src/diagnostics.sql"
} | duckdb -bail :memory:
