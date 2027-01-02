#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH CARGO_TARGET_DIR=$PWD/target/ghcn-rs
cd docs/work-packages/20261230-ghcn-rain-o7/raw
obs=$src/../rain-obstime
base=$src/../rain-grading/controls.sql
{
 sed -n '1,5p;11,18p;21,25p' "$base"
 cat <<'SQL'
SELECT IF(count(*)=0,'ok',error('donor overlap')) FROM sites JOIN donors USING(station);
COPY (SELECT station,a::BIGINT AS start_hr,vals FROM donors ORDER BY station) TO 'donors.parquet' (FORMAT parquet);
SQL
 sed -n '31,$p' "$base"
} |duckdb -list -bail :memory:
{
 sed -n '1,3p;/^CREATE TABLE reports AS/,$p' "$obs/check.sql" | sed 's|prior/alignment|alignment|;s/1564473/401033/'
} |duckdb -list -bail :memory:
if [[ -e ../artifacts/identity.csv ]];then cmp identity.csv ../artifacts/identity.csv;fi
cp combined/code/examples/{reader,constraint,base,shared,controls}.rs code/examples/
sed 's/== 1496/== 368/g' "$src/../rain-combined/model.rs" >code/examples/o7_base.rs
sed 's|prior/||g' "$obs/obstime.rs" >code/examples/o7_control.rs
for bin in o7_base o7_control;do
 cargo test --release --locked --manifest-path code/Cargo.toml --example "$bin"
done
cargo build --release --locked --manifest-path code/Cargo.toml --example o7_base --example o7_control
time "$CARGO_TARGET_DIR/release/examples/o7_base" > fits.csv
time "$CARGO_TARGET_DIR/release/examples/o7_control" > uptake.csv
