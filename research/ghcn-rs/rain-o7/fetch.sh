#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs
cd docs/work-packages/20261230-ghcn-rain-o7/raw
obs=$src/../rain-obstime
(cd era; if awk '{print "precipitation_"$1"/"$2"_"$3}' request | while read -r f;do test -s "$f" || exit 1; done; then exit 0;fi; sed -n '/^awk /,$p' "$src/../rain-combined/fetch.sh" | bash -eu -o pipefail) &
era_job=$!
sed -n '/^xargs /,$p' "$obs/fetch.sh" | bash -eu -o pipefail
sed 's/== 1061/== 265/' "$obs/cache.rs" >code/examples/o7_cache.rs
cargo run --release --locked --manifest-path code/Cargo.toml --example o7_cache
sed -n '/^# Remove/,$p' "$obs/cache.sh" | bash -eu -o pipefail
wait "$era_job"
