#!/bin/bash
set -euo pipefail
wp=$(cd "$(dirname "$0")" && pwd)
cd "$wp/../../.."
orig="$PWD/docs/work-packages/20261226-ghcn/raw"
hourly="$orig/hourly"
raw="$wp/raw"
mkdir -p "$raw" "$wp/artifacts"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/ghcn-rs}"
bin="$CARGO_TARGET_DIR/release/examples"
manifest=research/ghcn-rs/Cargo.toml
cargo test --locked --release --manifest-path "$manifest" --example eligibility
cargo build --locked --release --manifest-path "$manifest" --example eligibility --example assumed_zeros
(cd "$orig"; sed "s|@MASK@|$raw/daily.csv|" "$wp/daily.sql" | duckdb -bail -readonly us-1980-2025.duckdb)
cd "$raw"
screen="$hourly/national/screen-31a49834528e258e"
"$bin/assumed_zeros" "$hourly" > zeros.csv
"$bin/eligibility" "$screen" daily.csv > first.csv
sed "s|@HOURLY@|$hourly|g" "$wp/zeros.sql" | duckdb -bail :memory:
"$bin/eligibility" "$screen" daily.csv zslots.csv > cases.csv
sed "s|@HOURLY@|$hourly|g;s|@DAILY@|$orig/us-1980-2025.duckdb|g;s|@ART@|$wp/artifacts|g" "$wp/summary.sql" | duckdb -bail :memory:
