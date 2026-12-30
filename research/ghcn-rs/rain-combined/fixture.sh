#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH CARGO_TARGET_DIR=$PWD/target/ghcn-rs
cd docs/work-packages/20261230-ghcn-rain-combined/raw
# Retain the original national reader, presence checks and separate key writer.
{
 sed -e '/^fn mode(/,$d' -e 's/let phase = u32::from(Sha256::digest(id)\[0\]);/let mask = schedule(obs.len(), usize::from(Sha256::digest(format!("combined-v1\/{id}"))[0]));/' \
    -e 's/let g = mode(a + i - zone, phase);/let g = mask[i];/' \
    -e 's/rows.len() == 698/rows.len() == 1496/' -e 's/h12,full_month/h12,h24/' prior/code/examples/fixture.rs
 cat "$src/mask.rs"
} > code/examples/fixture.rs
cargo test --manifest-path code/Cargo.toml --locked --release --example fixture
cargo run --manifest-path code/Cargo.toml --locked --release --example fixture >counts.csv
duckdb -list -bail :memory: -c "SELECT cohort,count(*),sum(accepted),sum(missing),sum(visible),sum(h1+h6+h12+h24),sum(accepted-visible-h1-h6-h12-h24) AS removed FROM 'sites.csv' JOIN 'counts.csv' USING(station) GROUP BY ALL"
