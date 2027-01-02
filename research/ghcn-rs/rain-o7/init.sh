#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
pk=$PWD/docs/work-packages
export PATH=$pk/20261226-ghcn/raw/hourly/national/bin:$PATH CARGO_TARGET_DIR=$PWD/target/ghcn-rs
raw=$pk/20261230-ghcn-rain-o7/raw
mkdir -p "$raw"/{code/examples,inputs,keys,out,scores,grid,era,timed,soft,cache,transport} "$raw/../artifacts"
cd "$raw"
ln -sfn "$pk/20261230-ghcn-rain-combined/raw" combined
ln -sfn combined/prior/prior prior
ln -sfn combined/prior/regional.csv regional.csv
for x in screen stations.csv dev_ids hourly daily.duckdb panels.duckdb;do ln -sfn "combined/$x" "$x";done
ln -sfn ../combined/era/node_modules era/node_modules
cp combined/era/receive.mjs era/
cp -R combined/code/src code/
cp combined/code/Cargo.{toml,lock} code/
{ sed '/^CREATE TABLE eligible/,$d' "$src/../rain-confirm/roster.sql";cat "$src/roster.sql"; }|duckdb -list -bail :memory:
NODE_PATH=$pk/20261229-hourly-peaks/raw/node_modules node "$src/../rain-confirm/offsets.cjs" >offsets.csv
duckdb -list -bail :memory: -c "COPY (SELECT station,left(station,3) AS cohort,offset_hours,lo,hi,y,x FROM 'fresh.csv' JOIN 'offsets.csv' USING(station) ORDER BY station) TO 'bounds.csv' (HEADER)"
sed -e 's|prior/bounds.csv|bounds.csv|' -e 's/rows.len() == 1879/rows.len() == 452/' combined/code/examples/windows.rs > code/examples/o7_windows.rs
cargo run --manifest-path code/Cargo.toml --locked --release --example o7_windows > windows.csv
duckdb -bail -list :memory: < "$src/select.sql"
duckdb -bail -list :memory: < "$src/../rain-grading/plan.sql"
