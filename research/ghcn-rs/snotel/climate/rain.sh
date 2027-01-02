#!/bin/bash
set -euo pipefail
sn=$(cd "$(dirname "$0")/.." && pwd)
pa="$sn/../../../docs/work-packages/20261229-snotel-validation/raw"
cd rain
ln -s ../stations.parquet features.parquet
ln -s ../stations.parquet sites.parquet
ln -s "$pa/grid" .
ln -s "$pa/prism" .
ln -s "$pa/precip.parquet" .
{ echo '.bail on';echo "CREATE TEMP VIEW roster AS FROM 'sites.parquet';";sed -n '/^SELECT if(count(\*)=508/,$p' "$sn/validation-input.sql"; } |duckdb -list
time "$CARGO_TARGET_DIR/release/snotel-climate" release-rain
