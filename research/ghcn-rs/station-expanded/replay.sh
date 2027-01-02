#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
raw=$PWD/docs/work-packages/20261230-ghcn-multivariate/raw
old=$PWD/docs/work-packages/20261226-ghcn/raw
exe=$PWD/target/ghcn-rs/release/ghcn-expanded
export POLARS_MAX_THREADS=1 RAYON_NUM_THREADS=${RAYON_NUM_THREADS:-8}
if [[ -e $raw/output/weather.duckdb ]];then
 bash "$src/publish.sh"
 (cd "$raw/output";shasum -a 256 -c weather.duckdb.sha256)
 exit
fi
bash "$src/init.sh"
(cd "$raw";shasum -a 256 -c ../artifacts/expected.sha256)
bash "$src/bind.sh"
bash "$src/grid-plan.sh"
(bash "$src/era.sh" && bash "$src/pack.sh") &
era=$!
bash "$src/prism.sh" &
prism=$!
(bash "$src/sun.sh" && cd "$raw" && "$exe" sun) &
sun=$!
bash "$src/../temperature-terrain.sh" "$raw/sites.csv" "$raw/edges.csv" "$old/ned1/2024/ned1-2024.vrt" "$raw/dem"
(cd "$raw"; "$exe" stage)
bash "$src/vectors.sh"
wait "$sun"
wait "$prism"
wait "$era"
bash "$src/run.sh"
bash "$src/publish.sh"
