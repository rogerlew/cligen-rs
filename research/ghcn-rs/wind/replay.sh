#!/bin/bash
# From repository root. New directory as argument, optional prior raw cache.
set -euo pipefail
export LC_ALL=C POLARS_MAX_THREADS=1 RAYON_NUM_THREADS=${RAYON_NUM_THREADS:-10}
r=$PWD/research/ghcn-rs
v=$r/wind
a=$PWD/docs/work-packages/20261228-wind/artifacts
export PATH="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs
bin=$CARGO_TARGET_DIR/release/ghcn-wind
mkdir "$1"
work=$(cd "$1" && pwd)
if [[ $# -eq 2 ]];then
 cp "$2/huc.geojson" "$work/"
 mkdir "$work/met"
 cp -R "$2"/met/[uv]_* "$work/met/"
fi
cargo test --locked --manifest-path "$r/Cargo.toml" --bin ghcn-wind
cargo build --locked --release --manifest-path "$r/Cargo.toml" --bin ghcn-wind
bash "$v/prepare.sh" "$work"
(cd "$work"; shasum -a256 -c "$a/source.sha256")
if [[ $# -eq 1 ]];then bash "$v/fetch.sh" "$work";fi
(
 cd "$work"
 find met/[uv]_* -type f |sort |xargs shasum -a256 |shasum -a256 >grid.sha256
 cmp grid.sha256 "$a/grid.sha256"
 "$bin" pack .
 bash "$v/folds.sh"
 cmp inputs.sha256 "$a/inputs.sha256"
)
time bash "$v/predict.sh" "$work"
cmp "$work/forecasts.sha256" "$a/forecasts.sha256"
time bash "$v/score.sh" "$work"
for name in summary outages contrasts support gap-counts;do cmp "$work/$name.csv" "$a/$name.csv";done
echo 'Wind replay verified'
