#!/bin/bash
set -euo pipefail
runner=$PWD/research/ghcn-rs/predict-macos.sh
exe=$PWD/target/ghcn-rs/release/ghcn-wind
export RAYON_NUM_THREADS=${RAYON_NUM_THREADS:-10} POLARS_MAX_THREADS=1
cd "$1"
shasum -a256 -c inputs.sha256 >/dev/null
mkdir forecasts
echo fold,targets,beta_position,beta_shelter,load_s,terrain_s,w1_worker_s,w2_worker_s,w3_worker_s,wall_s >timings.csv
while read -r fold; do
 diff -qr cache "fold/$fold/inputs/cache" >/dev/null
 "$runner" "$exe" "fold/$fold" "forecasts/$fold" "$fold" >>timings.csv
done <folds
shasum -a256 forecasts/*/*.parquet > forecasts.sha256
