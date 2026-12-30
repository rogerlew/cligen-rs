#!/bin/bash
# The original combined native fixture must exist. No external runner is invoked.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH
bash "$src/fetch.sh"
bash "$src/cache.sh"
cd docs/work-packages/20261230-ghcn-rain-obstime/raw
duckdb -list -bail :memory: < "$src/check.sql"
cmp identity.csv ../artifacts/identity.csv
mkdir -p timed soft scores code/src
cp prior/code/examples/{reader,constraint}.rs code/examples/
cp "$src"/{obstime,score_clock}.rs code/examples/
cp "$src/../src/rng.rs" code/src/
sed -E '/^fn score\(/,$d; /^    (midnight|shifted|short|peak|high): /d' "$src/../rain-combined/score.rs" > code/examples/blocks.rs
ln -sfn prior/donors.parquet .
ln -sfn prior/edges.csv .
for bin in obstime score_clock;do
 cargo test --release --locked --manifest-path code/Cargo.toml --example "$bin"
done
cargo build --release --locked --manifest-path code/Cargo.toml --example obstime --example score_clock
time "$CARGO_TARGET_DIR/release/examples/obstime" > uptake.csv
time "$CARGO_TARGET_DIR/release/examples/score_clock" > coverage.csv
duckdb -list -bail :memory: < "$src/panel.sql"
duckdb -list -bail :memory: < "$src/report.sql"
cp "$src/paired_clock.rs" code/examples/
cargo test --release --locked --manifest-path code/Cargo.toml --example paired_clock
cargo run --release --locked --manifest-path code/Cargo.toml --example paired_clock > ../artifacts/paired.csv
duckdb -list -bail :memory: < "$src/panel_reference.sql"
