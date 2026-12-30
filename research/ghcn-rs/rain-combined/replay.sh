#!/bin/bash
# Native-only replay. Never invoke an external comparator from this script.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH
raw=$PWD/docs/work-packages/20261230-ghcn-rain-combined/raw
bash "$src/prepare.sh"
# Use the frozen local ERA5 transport cache when complete.
if ! (cd "$raw/era" && awk '{print "precipitation_"$1"/"$2"_"$3}' request | while read -r name;do test -s "$name" || exit 1;done);then
 bash "$src/fetch.sh"
fi
bash "$src/fixture.sh"
bash "$src/controls.sh"
(cd "$raw" && duckdb -list -bail :memory: < "$src/panel/select.sql")
bash "$src/build.sh"
(cd "$raw" && time "$CARGO_TARGET_DIR/release/examples/model" >fits.csv)
bash "$src/cutoff.sh"
cd "$raw"
for bin in score bootstrap; do
 cargo test --release --locked --manifest-path code/Cargo.toml --example "$bin"
done
cargo build --release --locked --manifest-path code/Cargo.toml --example score --example bootstrap
time "$CARGO_TARGET_DIR/release/examples/score" > natural.csv
time duckdb -list -bail :memory: < "$src/report.sql"
time "$CARGO_TARGET_DIR/release/examples/bootstrap" > ../artifacts/paired.csv
duckdb -list -bail :memory: < "$src/panel/reference.sql"
