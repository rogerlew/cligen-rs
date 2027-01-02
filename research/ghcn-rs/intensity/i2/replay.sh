#!/bin/bash
# Run from the repository root. Optional arguments are a new run path and a cache.
set -euo pipefail
export LC_ALL=C POLARS_MAX_THREADS=1
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/ghcn-rs}"
export PATH="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
pkg=$PWD/docs/work-packages/20261229-hourly-peaks-i2
art=$pkg/artifacts
src=$PWD/research/ghcn-rs
scripts=$src/intensity/i2
bin=$CARGO_TARGET_DIR/release/ghcn-gauge-pairs
run=${1:-"$pkg/raw/run-$(date -u +%Y%m%dT%H%M%SZ)-$$"}
cache=${2:-"$pkg/raw"}
mkdir -p "$cache"
cache=$(cd "$cache" && pwd)
mkdir "$run"
run=$(cd "$run" && pwd)
command -v duckdb >/dev/null
rustfmt --edition 2024 --check "$scripts/select.rs"
cargo test --locked --manifest-path "$src/Cargo.toml" --bin ghcn-gauge-pairs
cargo build --release --locked --manifest-path "$src/Cargo.toml" --bin ghcn-gauge-pairs
bash "$scripts/inventory.sh" "$cache"
bash "$scripts/fetch-de.sh" "$cache"
bash "$scripts/fetch-us.sh" "$cache"
(
  cd "$cache"
  cmp dwd/metadata.csv "$art/metadata.csv"
  cmp dwd/selected "$art/selected"
  shasum -a 256 -c "$art/sources.sha256"
)
mkdir "$run/preflight"
for region in us de; do
  "$bin" "preflight-$region" "$cache" "$run/preflight/$region"
  cmp "$run/preflight/$region/inventory.csv" "$art/$region.csv"
done
(cd "$run/preflight" && shasum -a 256 -c "$art/native.sha256" > "$run/native.log")
for mode in fixture serial; do
  if [[ $mode = serial ]]; then export RAYON_NUM_THREADS=1; fi
  "$bin" pair "$run/preflight" "$run/$mode"
  (
    cd "$run/$mode"
    cmp events.csv "$art/events.csv"
    shasum -a 256 -c "$art/paired.sha256" > "$run/$mode.log"
    duckdb -csv < "$scripts/check.sql"
    cp "$art/fixture.json" .
  )
done
echo "Verified $run/fixture"
