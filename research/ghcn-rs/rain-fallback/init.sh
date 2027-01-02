#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
old=$(cd "$src/../rain-grading" && pwd)
cd "$src/../../.."
pk=$PWD/docs/work-packages
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs PATH=$pk/20261226-ghcn/raw/hourly/national/bin:$PATH
raw=$pk/20261230-ghcn-rain-fallback/raw
dev=$pk/20261230-ghcn-rain-grading/raw
mkdir -p "$raw"/{dev,validation,code}
cd "$raw"
bash "$src/../station-national/bind.sh" "$raw/code"
mkdir -p code/examples
for set in dev validation;do
 mkdir -p "$set"/{out,scores}
 ln -sfn "$dev/edges.csv" "$set/edges.csv"
 ln -sfn "$raw/donors.parquet" "$set/donors.parquet"
done
for f in inputs keys sites.csv counts.csv;do ln -sfn "$dev/$f" "dev/$f";done
ln -sfn "$dev/grid" dev/dev_grid
ln -sf "$dev/panels.duckdb" panels.duckdb
cd validation
mkdir -p inputs keys era grid
ln -sfn "$dev/screen" screen
ln -sfn "$dev/hourly" hourly
ln -sfn "$dev/era/node_modules" era/node_modules
cp "$old/../station-reconstruction/receive.mjs" era/
duckdb -bail :memory: -c "COPY (SELECT b.*,s.lo AS old_lo,s.hi AS old_hi FROM '$dev/bounds.csv' b JOIN '../dev/sites.csv' s USING(station) ORDER BY station) TO 'combined.csv' (HEADER)"
{ sed -n -e '1,6p' -e '/^type Span/p' -e '/^fn trim(/,/^}/p' -e '/^fn load(/,/^}/p' "$src/../examples/eligibility.rs"|sed 's/collections::BTreeMap, //'; cat "$src/select.rs"; } >../code/examples/select.rs
cargo test --manifest-path ../code/Cargo.toml --locked --release --example select
cargo run --manifest-path ../code/Cargo.toml --locked --release --example select > sites.csv
duckdb -bail :memory: < "$old/plan.sql"
