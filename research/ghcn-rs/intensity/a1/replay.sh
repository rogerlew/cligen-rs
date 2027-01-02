#!/bin/bash
# Run from the repository root. Data and per-day forecasts stay under ignored raw/.
set -euo pipefail
export CARGO_TARGET_DIR="$PWD/target"
export PATH="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
src=$PWD/research/ghcn-rs/intensity/a1
input=$PWD/docs/work-packages/20261229-hourly-peaks-i2/raw/preflight/us
pkg=$PWD/docs/work-packages/20261230-station-alpha-a1
bin=$CARGO_TARGET_DIR/release/station-alpha-a1
bash "$src/inputs.sh"
cd "$src"
cargo fmt --check
cargo test --release --locked
cargo clippy --release --locked --all-targets -- -D warnings
cargo build --release --locked
cd "$pkg/raw"
"$bin" fixture "$input" "$PWD"
duckdb -csv < "$src/preflight.sql" > preflight.log
cmp inventory.csv ../artifacts/inventory.csv
shasum -a256 -c ../artifacts/fixture.sha256
time "$bin" evaluate "$input" "$PWD" > eval.log
LC_ALL=C sort eval.log | uniq -c > warnings.txt
duckdb -csv < "$src/score.sql" > score.log
for name in within_site.csv exceedances.csv daily.csv metrics.csv stations.csv sensitivity.csv warnings.txt; do
  cmp "$name" "../artifacts/$name"
done
