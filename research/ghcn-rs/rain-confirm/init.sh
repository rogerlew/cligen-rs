#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
old=$src/../rain-grading
cd "$src/../../.."
pk=$PWD/docs/work-packages
export PATH=$pk/20261226-ghcn/raw/hourly/national/bin:$PATH CARGO_TARGET_DIR=$PWD/target/ghcn-rs
raw=$pk/20261230-ghcn-rain-confirm/raw
mkdir -p "$raw"/{inputs,keys,out,scores,era,grid}
cd "$raw"
ln -sfn "$pk/20261230-ghcn-rain-grading/raw" prior
ln -sfn "$pk/20261226-ghcn/raw/hourly" hourly
ln -sfn "$pk/20261228-ghcnh-imputation/artifacts/regional-sites.csv" regional.csv
ln -sfn prior/stations.csv stations.csv
ln -sfn prior/screen screen
ln -sfn "$pk/20261229-station-national/raw/era/node_modules" era/node_modules
cp "$old/../station-reconstruction/receive.mjs" era/
duckdb -bail :memory: < "$src/roster.sql"
NODE_PATH=$pk/20261229-hourly-peaks/raw/node_modules node "$src/offsets.cjs" > offsets.csv
duckdb -bail :memory: -c "COPY (SELECT station,cohort,offset_hours,lo,hi,y,x FROM 'candidates.csv' JOIN 'offsets.csv' USING(station) ORDER BY station) TO 'bounds.csv' (HEADER)"
bash "$src/../station-national/bind.sh" "$raw/code"
mkdir -p code/examples
{ sed -n -e '1,6p' -e '/^type Span/p' -e '/^fn trim(/,/^}/p' -e '/^fn load(/,/^}/p' "$src/../examples/eligibility.rs"|sed 's/collections::BTreeMap, //'
 sed 's/rows.len()==1077/!rows.is_empty()/;s/rows.len() == 1077/!rows.is_empty()/;s/let rain=trim(.*$/let Some(rain)=trim(\&mask,r0,2) else{return Ok(String::new())};/;s/ensure!(a<b .*/if nd<730{return Ok(String::new())}/;s/println!("{l}")/if !l.is_empty(){println!("{l}")}/' "$old/choose.rs"; } > code/examples/choose.rs
cargo run --manifest-path code/Cargo.toml --release --locked --example choose > windows.csv
duckdb -bail :memory: < "$src/choose.sql"
duckdb -bail :memory: < "$old/plan.sql"
