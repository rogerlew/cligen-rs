#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
pk=$PWD/docs/work-packages
export PATH=$pk/20261226-ghcn/raw/hourly/national/bin:$PATH CARGO_TARGET_DIR=$PWD/target/ghcn-rs
raw=$pk/20261230-ghcn-rain-partial/raw
mkdir -p "$raw"/{dev,validation,midnight}/{inputs,keys,out,scores}
cd "$raw"
ln -sfn "$pk/20261230-ghcn-rain-confirm/raw" prior
mkdir -p code/examples code/src
cp prior/code/Cargo.{toml,lock} code/
cp "$src/../src/rng.rs" code/src/
# Use only the masked donor reader and ERA5/station transforms.
{
 echo 'use anyhow::{Context,Result,ensure};use polars_core::prelude::*;use polars_io::prelude::*;use rayon::prelude::*;use std::{fs::File,collections::BTreeMap};'
 sed -n '1,6p;/^struct Weather {/,/^}/p' prior/code/src/storm_kernel.rs
 cat prior/code/examples/spike.rs
 sed -n '/^fn frame(/,/^fn chunk(/{ /^fn chunk(/!p; }' prior/code/examples/shared.rs
 sed -n '/^fn sum(/,/^fn copy_visible(/{ /^fn copy_visible(/!p; }' "$src/../rain-fallback/fallback.rs"
} > code/examples/shared.rs
duckdb -bail :memory: <<'SQL'
CREATE TABLE roster AS SELECT *,if(row_number() OVER(PARTITION BY cohort ORDER BY sha256('partial-v1/'||station))%2=0,'dev','validation') AS part FROM 'prior/sites.csv';
SELECT IF(count(*)=698 AND count(DISTINCT station)=698 AND sum(hi-lo)=29737056,'ok',error('original roster')) FROM roster;
COPY (FROM roster WHERE part='dev' ORDER BY station) TO 'dev/sites.csv' (HEADER);
COPY (FROM roster WHERE part='validation' ORDER BY station) TO 'validation/sites.csv' (HEADER);
SQL
sed "s/,validation$/,midnight/" validation/sites.csv > midnight/sites.csv
for set in dev validation midnight;do
 for f in donors.parquet edges.csv grid;do ln -sfn "$raw/prior/$f" "$set/$f";done
done
cp "$src/fixture.rs" code/examples/
cargo test --locked --release --manifest-path code/Cargo.toml --example fixture
cargo run --locked --release --manifest-path code/Cargo.toml --example fixture >counts.csv
duckdb -list -bail :memory: -c "SELECT part,network,count(*),sum(n),sum(visible),sum(answers),sum(blocks),sum(whole) FROM 'counts.csv' GROUP BY ALL ORDER BY 1,2"
