#!/bin/bash
# Reproduce the frozen A7 test. Run from repository root.
set -euo pipefail
root=$PWD
export PATH="$root/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
export POLARS_MAX_THREADS=1
src=$root/research/ghcn-rs/intensity/a7
raw=$root/docs/work-packages/20261230-station-alpha-a7/raw
shasum -a256 --quiet -c "$root/docs/work-packages/20261230-station-alpha-a7/artifacts/config.sha256"
bash "$src/inputs.sh"
(cd "$src/../a1"
 export CARGO_TARGET_DIR=$root/target
 cargo fmt --check
 cargo clippy --release --locked --all-targets -- -D warnings
 cargo test --release --locked
 cargo build --release --locked)
export CARGO_TARGET_DIR=$root/target/ghcn-rs
rustfmt --edition 2024 --check research/ghcn-rs/src/bin/ghcn-alpha-a2.rs
args=(--locked --release --manifest-path research/ghcn-rs/Cargo.toml --bin ghcn-alpha-a2)
cargo test "${args[@]}"
cargo clippy "${args[@]}" -- -D warnings
cargo build "${args[@]}"
rustfmt --edition 2024 --check "$src/bootstrap.rs"
rustc --edition 2024 -O research/ghcn-rs/intensity/a7/bootstrap.rs -o "$raw/resample"
"$root/target/release/station-alpha-a1" forward-a7 "$raw" "$raw" > "$raw/fixture.log" 2>&1
(
 cd "$raw"
 duckdb -csv < "$src/prepare.sql" >prepare.log
 for f in sites.csv inventory.csv calendar.csv;do cmp "$f" "../artifacts/$f";done
)
bash "$src/predict.sh"
cd "$raw"
cmp forecasts.sha256 ../artifacts/forecasts.sha256
duckdb -csv < "$src/score.sql" >score.log
./resample < pairs.csv > comparisons.csv
duckdb -csv < "$src/events.sql" >events.log
for f in comparisons.csv metrics.csv stations.csv folds.csv support.csv;do cmp "$f" "../artifacts/$f";done
node "$src/report.cjs" >report.html
cmp report.html ../report.html
