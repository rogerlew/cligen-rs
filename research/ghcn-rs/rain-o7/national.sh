#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH CARGO_TARGET_DIR=$PWD/target/ghcn-rs
cd docs/work-packages/20261230-ghcn-rain-o7/raw
mkdir -p national/{cache,transport,out,grid,timed,soft,scores}
cd national
obs=$src/../rain-obstime
for f in sites.csv alignment.parquet inputs keys counts.csv control.parquet edges.csv donors.parquet daily.duckdb era;do ln -sfn "../prior/$f" "$f";done
duckdb -list -bail :memory: <<'SQL'
SELECT IF(count(*)=1077 AND count(DISTINCT station)=1077 AND sum(hi-lo)=47190216
 AND sum(accepted)=45282594 AND sum(complete_days)=1849997
 AND sum(visible)=30985575 AND sum(day+week+month)=14297016
 AND countif(missing+visible+day+week+month<>hi-lo)=0 AND bool_and((lo+offset_hours)%24=0 AND (hi-lo)%24=0),
 'ok',error('calendar changed')) FROM 'sites.csv' JOIN 'counts.csv' USING(station);
SELECT IF(count(*)=47190216 AND count(observed)=30985575 AND countif(gap<>0 AND observed IS NOT NULL)=0,'ok',error('visibility'))
 FROM 'inputs/*.parquet';
SQL
duckdb -list -bail :memory: < "$src/national-daily.sql"
sed -n '/^xargs /,$p' "$obs/fetch.sh" | bash -eu -o pipefail
sed 's/== 1061/== 63/' "$obs/cache.rs" >../code/examples/national_cache.rs
cargo run --release --locked --manifest-path ../code/Cargo.toml --example national_cache
sed -n '/^# Remove/,$p' "$obs/cache.sh" | bash -eu -o pipefail
sed -n '1,3p;/^CREATE TABLE reports AS/,$p' "$obs/check.sql" | sed 's|prior/alignment|alignment|;s/1564473/112281/;s|../artifacts/metadata|../../artifacts/national-metadata|' | duckdb -list -bail :memory:
if [[ -e ../../artifacts/national-identity.csv ]];then cmp identity.csv ../../artifacts/national-identity.csv;fi
sed 's/== 1496/== 1077/g' "$src/../rain-combined/model.rs" >../code/examples/national_base.rs
cargo run --release --locked --manifest-path ../code/Cargo.toml --example national_base > fits.csv
cargo run --release --locked --manifest-path ../code/Cargo.toml --example o7_control > uptake.csv
