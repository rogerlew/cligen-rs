#!/bin/bash
# Run from repository root. Optional second argument overrides the W0–W3 work directory.
set -euo pipefail
export LC_ALL=C POLARS_MAX_THREADS=1
r=$PWD/research/ghcn-rs
here=$r/wind/hybrid
p=$PWD/docs/work-packages
prior=${2:-$p/20261228-wind/raw}
export PATH="$p/20261226-ghcn/raw/hourly/national/bin:$PATH"
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs
exe=$CARGO_TARGET_DIR/release/ghcn-wind
cargo test --locked --manifest-path "$r/Cargo.toml" --bin ghcn-wind
cargo build --locked --release --manifest-path "$r/Cargo.toml" --bin ghcn-wind
mkdir "$1"
base=$(cd "$1" && pwd)
run_pass() {
 local scope=$1 root=$2 a=$3
 shift 3
 bash "$here/stage.sh" "$prior" "$root" "$@"
 cmp "$root/mask.sha256" "$a/mask.sha256"
 cmp "$root/inputs.sha256" "$a/inputs.sha256"
 echo 'threads,load_s,compute_s,write_s,wall_s' > "$root/timings.csv"
 for n in 10 1;do
  local dest=pred
  if [[ $n == 1 ]];then dest=single;fi
  RAYON_NUM_THREADS=$n "$r/predict-macos.sh" "$exe" "$root/fixture" "$root/$dest" "$scope" >> "$root/timings.csv"
 done
 diff -qr "$root/pred" "$root/single"
 (cd "$root";shasum -a256 pred/*.parquet >forecasts.sha256)
 cmp "$root/forecasts.sha256" "$a/forecasts.sha256"
 time bash "$here/score.sh" "$root" "$scope"
 for file in scores contrasts support coverage;do cmp "$root/$file.csv" "$a/$file.csv";done
}
receipts=$p/20261228-wind-hybrid/artifacts
run_pass hybrid "$base" "$receipts"
mkdir "$base/guard"
run_pass hybrid-guard "$base/guard" "$receipts/guard" "$base"
echo 'Verified both wind schedules and one-worker parity.'
