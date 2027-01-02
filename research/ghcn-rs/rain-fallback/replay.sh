#!/bin/bash
# Requires the original hourly archive and completed rain-grading fixture.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
pk=$PWD/docs/work-packages
export PATH=$pk/20261226-ghcn/raw/hourly/national/bin:$PATH CARGO_TARGET_DIR=$PWD/target/ghcn-rs
raw=$pk/20261230-ghcn-rain-fallback/raw
bash "$src/init.sh"
bash "$src/fetch.sh" > "$raw/fetch.log" 2>&1 &
pid=$!
bash "$src/fixture.sh"
bash "$src/build.sh"
for set in dev validation;do
 if [[ $set == validation ]];then wait "$pid";fi
 (cd "$raw/$set"; "$CARGO_TARGET_DIR/release/examples/fallback" >fit.csv)
 bash "$src/score.sh" "$set"
 (cd "$raw/$set"; sed "s/@RUN@/$set/g" "$src/report.sql" |duckdb -bail :memory:)
done
# Daily-source availability and peak bins are post-fit diagnostics only.
for set in dev validation;do bash "$src/diagnostics.sh" "$set";done
cargo clippy --manifest-path "$raw/code/Cargo.toml" --release --locked --example select --example fixture --example fallback --example evaluate -- -D warnings
