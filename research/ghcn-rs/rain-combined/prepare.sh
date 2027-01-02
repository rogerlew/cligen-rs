#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
pk=$PWD/docs/work-packages
export PATH=$pk/20261226-ghcn/raw/hourly/national/bin:$PATH CARGO_TARGET_DIR=$PWD/target/ghcn-rs
raw=$pk/20261230-ghcn-rain-combined/raw
mkdir -p "$raw"/{code/examples,inputs,keys,out,scores,grid,era} "$raw/../artifacts"
cd "$raw"
ln -sfn "$pk/20261230-ghcn-rain-confirm/raw" prior
ln -sfn "$pk/20261226-ghcn/raw/hourly" hourly
ln -sfn "$pk/20261226-ghcn/raw/us-1980-2025.duckdb" daily.duckdb
for x in screen stations.csv dev_ids;do ln -sfn "prior/$x" "$x";done
ln -sfn hourly/national/panels.duckdb panels.duckdb
ln -sfn "$pk/20261229-station-national/raw/era/node_modules" era/node_modules
cp prior/era/receive.mjs era/
cp -R prior/code/src code/
cp prior/code/Cargo.{toml,lock} code/
cp prior/code/examples/spike.rs code/examples/
{ sed '/^fn main()/,$d' prior/code/examples/choose.rs;cat "$src/windows.rs"; } > code/examples/windows.rs
cargo run --manifest-path code/Cargo.toml --locked --release --example windows >windows.csv
duckdb -bail -list :memory: < "$src/select.sql"
duckdb -bail -list :memory: < "$src/../rain-grading/plan.sql"
