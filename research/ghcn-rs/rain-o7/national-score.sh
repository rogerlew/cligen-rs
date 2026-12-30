#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH CARGO_TARGET_DIR=$PWD/target/ghcn-rs
cd docs/work-packages/20261230-ghcn-rain-o7/raw/national
old=$src/../rain-grading
# Score the same month/day geometry. The route column still describes D5 calendar-day controls.
sed -e '/let \[era, storm, hybrid\] =/c\
    let soft = read("soft",id,a,b)?;\
    let status = read("timed",id,a,b)?;\
    let extra = status.column("status")?.i32()?;\
    let era = out.column("F0")?.f64()?;\
    let d5 = out.column("D5")?.f64()?;\
    let o7 = soft.column("O7")?.f64()?;
' -e '/"era", "storm", "hybrid"/d' -e 's/(z > 0 || h == p)/(extra.get(i).context("extra")? > 0 || h == p)/' \
 -e 's/== 1048/== 1077/;s/45922200/47190216/;s/storm/d5/g;s/hybrid/o7/g' "$old/score.rs" >../code/examples/national_score.rs
duckdb -list -bail :memory: -c "COPY (SELECT station,'ok' AS status FROM 'fits.csv' ORDER BY station) TO 'status.csv' (HEADER)"
cargo run --release --locked --manifest-path ../code/Cargo.toml --example national_score
{
 sed -n '1,10p;36,66p' "$old/report.sql" | sed 's/storm/d5/g;s/hybrid/o7/g'
 cat "$src/national-report.sql"
} | duckdb -list -bail :memory:
