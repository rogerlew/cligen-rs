#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export CARGO_TARGET_DIR="$PWD/target/ghcn-rs"
pk=$PWD/docs/work-packages
cd "$pk/20261230-ghcn-rain-grading/raw"
ln -sfn "$pk/20261226-ghcn/raw/hourly" hourly
cp "$src/fixture.rs" code/examples/
sed -n '/^fn spike(/,/^}/p' code/src/rain.rs >code/examples/spike.rs
cargo test --locked --manifest-path code/Cargo.toml --release --example fixture
cargo run --locked --manifest-path code/Cargo.toml --release --example fixture >counts.csv
