#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
old=$src/../rain-grading
cd "$src/../../.."
export CARGO_TARGET_DIR="$PWD/target/ghcn-rs" PATH="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
cd docs/work-packages/20261230-ghcn-rain-confirm/raw
ln -sf prior/dev_ids dev_ids
sed -n '/^fn spike(/,/^}/p' code/src/rain.rs >code/examples/spike.rs
{ sed -e '/^fn mode(/,/^}/d' -e '/^#\[test\]/,$d' -e 's/1077/698/' -e 's/mode(date(a + i - zone), phase)/mode(a + i - zone, phase)/' \
 -e 's/usize; 5/usize; 6/' -e 's/\[0; 5\]/[0; 6]/' -e 's/(_, 7) => 3/(_, 6) => 3, (_, 12) => 4/' -e 's/_ => 4/_ => 5/' \
 -e 's/visible,day,week,month/visible,h1,h6,h12,full_month/' -e 's/{},{},{},{},{},{}/{},{},{},{},{},{},{}/' -e 's/n\[4\]);/n[4],n[5]);/' "$old/fixture.rs"
 cat "$src/mask.rs"; } >code/examples/fixture.rs
cargo test --release --locked --manifest-path code/Cargo.toml --example fixture
cargo run --release --locked --manifest-path code/Cargo.toml --example fixture > counts.csv
{
 echo "ATTACH 'hourly/national/panels.duckdb' AS p (READ_ONLY); CREATE TABLE sites AS SELECT * FROM 'sites.csv' JOIN 'stations.csv' USING(station);"
 sed -n '11,18p;21,22p' "$old/controls.sql"
 cat <<'SQL'
SELECT IF(count(*)=0,'ok',error('target in donor panel')) FROM donors JOIN sites USING(station);
COPY (SELECT station,a::BIGINT AS start_hr,vals FROM donors ORDER BY station) TO 'donors.parquet' (FORMAT parquet);
SELECT cohort,count(*),sum(hi-lo),sum(accepted),sum(complete_days),sum(visible),sum(h1),sum(h6),sum(h12),sum(full_month),
 sum(accepted-visible-h1-h6-h12-full_month) AS removed FROM sites JOIN 'counts.csv' USING(station) GROUP BY 1;
SQL
} | duckdb -bail :memory:
