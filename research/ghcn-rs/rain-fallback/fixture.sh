#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
old=$(cd "$src/../rain-grading" && pwd)
cd "$src/../../.."
export CARGO_TARGET_DIR="$PWD/target/ghcn-rs" PATH="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
cd docs/work-packages/20261230-ghcn-rain-fallback/raw
cp "$old/fixture.rs" code/examples/
sed -n '/^fn spike(/,/^}/p' code/src/rain.rs >code/examples/spike.rs
(cd validation;cargo run --release --locked --manifest-path ../code/Cargo.toml --example fixture > counts.csv)
duckdb -bail :memory: < "$src/donors.sql"
