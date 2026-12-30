#!/bin/bash
# Run on the Mac with the eligibility masks, national hourly/daily inputs,
# I0 timezone dependency and national Open-Meteo reader already installed.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
pk=$PWD/docs/work-packages
export PATH=$pk/20261226-ghcn/raw/hourly/national/bin:$PATH
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs
raw=$pk/20261230-ghcn-rain-grading/raw
bash "$src/prepare.sh"
bash "$src/fetch.sh" > "$raw/era.log" &
pid=$!
bash "$src/stage.sh"
(cd "$raw";duckdb -bail :memory: < "$src/controls.sql")
wait "$pid"
bash "$src/fit.sh"
bash "$src/score.sh"
cargo clippy --manifest-path "$raw/code/Cargo.toml" --locked --release --example choose --example fixture --example model --example score -- -D warnings
