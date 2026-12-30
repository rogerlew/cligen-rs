#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
pk=$PWD/docs/work-packages
h=$pk/20261226-ghcn/raw/hourly
elig=$pk/20261230-ghcn-eligibility/raw
raw=$pk/20261230-ghcn-rain-grading/raw
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs PATH=$h/national/bin:$PATH LC_ALL=C
mkdir -p "$raw"/{era,grid,inputs,keys,out}
cd "$raw"
ln -sfn "$h/national/screen-31a49834528e258e" screen
ln -sf "$pk/20261229-station-records/raw/stations.csv" stations.csv
ln -sf "$h/national/panels.duckdb" panels.duckdb
ln -sf "$pk/20261226-ghcn/raw/us-1980-2025.duckdb" daily.duckdb
ln -sf "$pk/20261229-station-national/raw/dev_ids" dev_ids
ln -sfn "$pk/20261229-station-national/raw/era/node_modules" era/node_modules
cp "$src/../station-reconstruction/receive.mjs" era/
{ echo station; awk -F, 'FNR>1{print $1}' "$elig/"{hourly,daily}-candidates.csv|sort; } > selected.csv
sed 's/ids.size,202/ids.size,1077/' "$src/../intensity/offsets.cjs" > offsets.cjs
NODE_PATH=$pk/20261229-hourly-peaks/raw/node_modules node offsets.cjs >offsets.csv
duckdb -bail :memory: <<SQL
COPY (WITH r AS (
 SELECT station,'hourly' AS cohort,date_diff('hour',TIMESTAMP '1980-01-01',first_utc) lo,
 date_diff('hour',TIMESTAMP '1980-01-01',end_exclusive_utc) hi FROM '$elig/hourly-candidates.csv'
 UNION ALL SELECT station,'daily',(first_day-DATE '1980-01-01')*24,(last_day+1-DATE '1980-01-01')*24 FROM '$elig/daily-candidates.csv')
 SELECT r.*,round((lat+90)*4)::INT y,round((lon+180)*4)::INT x,offset_hours
 FROM r JOIN 'stations.csv' USING(station) JOIN 'offsets.csv' USING(station) ORDER BY station)
 TO 'base.csv' (HEADER);
COPY (SELECT station,cohort,offset_hours,lo,hi,y,x FROM 'base.csv') TO 'bounds.csv' (HEADER);
SQL
bash "$src/../station-national/bind.sh" "$raw/code"
mkdir -p code/examples
{ sed -n -e '1,6p' -e '/^type Span/p' -e '/^fn trim(/,/^}/p' -e '/^fn load(/,/^}/p' "$src/../examples/eligibility.rs"|sed 's/collections::BTreeMap, //'; cat "$src/choose.rs"; } >code/examples/choose.rs
cargo run --manifest-path code/Cargo.toml --release --locked --example choose > sites.csv
duckdb -bail :memory: < "$src/plan.sql"
