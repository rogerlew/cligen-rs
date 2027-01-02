#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
pk=$PWD/docs/work-packages
export PATH=$pk/20261226-ghcn/raw/hourly/national/bin:$PATH CARGO_TARGET_DIR=$PWD/target/ghcn-rs
raw=$pk/20261230-ghcn-rain-clock/raw
mkdir -p "$raw"/{code/src,code/examples,inputs,keys,out,scores} "$raw/../artifacts"
cd "$raw"
prior=$pk/20261230-ghcn-rain-confirm/raw
for f in inputs grid donors.parquet edges.csv;do ln -sfn "$prior/$f" "prior-$f";done
cp "$prior"/code/Cargo.{toml,lock} code/
cp "$pk/20261230-ghcn-rain-partial/raw/code/examples/shared.rs" code/examples/
cp "$src/../src/rng.rs" code/src/
cp "$src"/*.rs code/examples/
ln -sfn "$pk/20261230-ghcn-rain-local/raw/inputs" previous
sed -n "/^fn fresh(/,/^}/p" "$src/../rain-local/fixture.rs" >code/examples/calendar.rs
sed -n "1,/^fn run(/{ /^fn run(/!p; }" "$src/../rain-local/model.rs" | sed "/^const MODELS:/d" >code/examples/base.rs
ln -sfn prior-edges.csv edges.csv
ln -sfn prior-donors.parquet donors.parquet
duckdb -bail -list :memory: <<SQL
CREATE TABLE sites AS FROM '$pk/20261230-ghcn-rain-partial/raw/dev/sites.csv';
SELECT IF(count(*)=349 AND count(DISTINCT station)=349 AND sum(hi-lo)=14917320 AND countif(station='USW00023141')=0 AND countif(left(station,3)='USC')=256,'ok',error('roster')) FROM sites;
SELECT IF(count(*)=0,'ok',error('reused test station or donor')) FROM sites JOIN (
 SELECT station FROM '$pk/20261230-ghcn-rain-partial/raw/validation/sites.csv' UNION SELECT station FROM 'donors.parquet') j USING(station);
COPY (FROM sites ORDER BY station) TO 'sites.csv' (HEADER);
SQL
cargo test --locked --manifest-path code/Cargo.toml --release --example fixture
cargo run --locked --manifest-path code/Cargo.toml --release --example fixture > counts.csv
duckdb -list -bail :memory: -c "SELECT network,count(*),sum(n),sum(visible),sum(answers),sum(blocks),sum(whole) FROM 'counts.csv' GROUP BY GROUPING SETS ((network),()) ORDER BY 1"
# The reviewed scorer changes only in candidate names and fixture counts.
sed -e 's/"C0", "C1", "C2", "C3", "C4"/"C3", "C5", "C7", "C8"/' \
    -e '/let expected = match/,/^    };/c\
    let expected = [9225645,637645,91421,85418];
' "$src/../rain-partial/score.rs" > code/examples/score.rs
