#!/bin/bash
# Requires the v3 inputs and original national Parquet. Outputs are separate.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH
raw=$PWD/docs/work-packages/20261230-ghcn-rain-rebuild/raw
if [[ -f $raw/output/climate.duckdb ]];then
 (cd "$raw/output";shasum -a256 -c climate.duckdb.sha256)
 (cd "$raw";duckdb -readonly -list output/climate.duckdb < "$src/check.sql")
 exit
fi
if [[ -f $raw/output/build.duckdb ]];then
 echo 'Resume a partial build with assemble.sh, finish.sh and publish.sh.' >&2;exit 1
fi
for step in init extract prepare model i7 assemble finish publish;do
 time bash "$src/$step.sh"
done
