#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH CARGO_TARGET_DIR=$PWD/target/ghcn-rs
cd docs/work-packages/20261230-ghcn-rain-o7/raw
cp combined/code/examples/spike.rs code/examples/
sed -e 's/combined-v1/o7-confirm-v1/' -e 's/rows.len() == 1496/rows.len() == 368/' combined/code/examples/fixture.rs > code/examples/o7_fixture.rs
cargo test --manifest-path code/Cargo.toml --release --locked --example o7_fixture
cargo run --manifest-path code/Cargo.toml --release --locked --example o7_fixture > counts.csv
duckdb -list -bail :memory: -c "select count(*),sum(hi-lo),sum(accepted),sum(complete_days),sum(visible),sum(h1+h6+h12+h24),sum(missing) from 'sites.csv' join 'counts.csv' using(station)"
duckdb -list -bail :memory: <<'SQL'
SELECT IF(count(*)=368 AND count(DISTINCT station)=368 AND countif(coverage<0.9)=350
 AND sum(hi-lo)=16129296 AND sum(accepted)=9717488 AND sum(complete_days)=386652
 AND sum(visible)=9031766 AND sum(h1+h6+h12+h24)=685721 AND sum(missing)=6411809
 AND bool_and((lo+offset_hours)%24=0 AND (hi-lo)=24*(make_date(first_year+5,1,1)-make_date(first_year,1,1))
 AND date '1980-01-01'+((lo+offset_hours)//24)::INT=make_date(first_year,1,1)
 AND missing+visible+h1+h6+h12+h24=hi-lo),'ok',error('calendar or mask')) FROM 'sites.csv' JOIN 'counts.csv' USING(station);
SELECT IF(count(*)=16129296 AND count(observed)=9031766 AND countif(gap<>0 AND observed IS NOT NULL)=0,'ok',error('visible reports'))
 FROM 'inputs/*.parquet';
SELECT IF(count(*)=0,'ok',error('station reuse')) FROM 'sites.csv'
 SEMI JOIN (SELECT station FROM 'prior/sites.csv' UNION SELECT station FROM 'combined/sites.csv' UNION
 SELECT station FROM 'combined/prior/sites.csv' UNION SELECT donor FROM 'combined/edges.csv' UNION
 SELECT donor FROM 'prior/edges.csv' UNION SELECT donor FROM 'combined/prior/edges.csv') USING(station);
SQL
sed -e 's|prior/daily.duckdb|daily.duckdb|' -e 's/1061/265/;s/1564473/401033/' "$src/../rain-obstime/daily.sql" | duckdb -bail -list :memory:
