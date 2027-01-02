#!/bin/bash
# From the checkout root. Rebuild on request, never replace an existing fixture.
set -euo pipefail
r=research/ghcn-rs
p=$PWD/docs/work-packages/20261228-solar
a=$p/artifacts
raw=$p/raw
national=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national
export PATH="$national/bin:$PATH" POLARS_MAX_THREADS=1
export CARGO_TARGET_DIR="$PWD/target/ghcn-rs"
cargo build --locked --manifest-path "$r/Cargo.toml" --release --bin ghcn-solar
exe=$CARGO_TARGET_DIR/release/ghcn-solar
if [[ ! -d "$raw/fixture" ]]; then
  (cd "$raw" && shasum -a256 -c "$a/source.sha256" >/dev/null)
  "$exe" stage "$raw" "$national/mask-1397b0e217b4e086/dev" > "$raw/preflight"
  cmp "$a/preflight.csv" "$raw/preflight"
fi
(cd "$raw/fixture" && shasum -a256 -c "$a/fixture.sha256" >/dev/null)
for workers in 10 1;do
  run=$(mktemp -d "$raw/run-XXXXXX")
  RAYON_NUM_THREADS=$workers "$r/predict-macos.sh" "$exe" "$raw/fixture" "$run/forecasts" all
  bash "$r/solar/score.sh" "$run"
  cmp "$run/summary.csv" "$a/summary.csv"
  cmp "$run/sites.csv" "$a/sites.csv"
  cmp "$run/sensitivity.csv" "$a/sensitivity.csv"
done
