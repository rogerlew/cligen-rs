#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
pk=$(cd "$src/../../../docs/work-packages" && pwd)
export PATH=$pk/20261226-ghcn/raw/hourly/national/bin:$PATH
raw=$pk/20261230-ghcn-climate/raw
mkdir -p "$raw"/{cache,transport,rain,output,i7}
cd "$raw"
ln -sfn "$pk/20261230-ghcn-multivariate/raw" weather
ln -sfn "$pk/20261226-ghcn/raw/us-1980-2025.duckdb" daily.duckdb
ln -sfn weather/output/weather.duckdb weather.duckdb
ln -sfn weather/national/factors.parquet factors.parquet
duckdb -list -bail -readonly weather.duckdb < "$src/preflight.sql"
