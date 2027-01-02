#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs
raw=$PWD/docs/work-packages/20261230-ghcn-rain-confirm/raw
bash "$src/init.sh"
bash "$src/fetch.sh" > "$raw/fetch.log" 2>&1 &
pid=$!
bash "$src/fixture.sh"
wait "$pid"
for job in fit score report;do bash "$src/$job.sh";done
cargo clippy --release --locked --manifest-path "$raw/code/Cargo.toml" --example choose --example fixture --example fallback --example score --example bootstrap -- -D warnings
