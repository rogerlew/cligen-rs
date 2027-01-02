#!/bin/bash
# Offline replay of native evidence and synthetic gate checks only.
set -euo pipefail
r=research/ghcn-rs
d=$PWD/docs/work-packages
p=$d/20261228-solar-comparison
a=$p/artifacts
v=$r/solar-comparison
export PATH="$d/20261226-ghcn/raw/hourly/national/bin:$PATH"
export CARGO_TARGET_DIR="$PWD/target/ghcn-rs" POLARS_MAX_THREADS=1 RAYON_NUM_THREADS=10
w=$(mktemp -d "$p/raw/replay-XXXXXX")
mkdir "$w/data"
cp "$p/raw/data"/weather.{parquet,json} "$w/data"
(cd "$w/data";grep '  weather\.' "$a/fixture.sha256" |shasum -a256 -c -)
cargo build --locked --manifest-path "$r/Cargo.toml" --release --bin ghcn-solar
"$r/predict-macos.sh" "$CARGO_TARGET_DIR/release/ghcn-solar" "$d/20261228-solar/raw/fixture" "$w/forecasts" all
bash "$v/stage.sh" "$w/data" "$w/forecasts"
bash "$v/native.sh" "$w/data"
(cd "$w/data";shasum -a256 -c "$a/fixture.sha256")
bash "$v/prepare.sh" "$w"
(cd "$w";node test.mjs;node synthetic.mjs)
bash "$v/interior.sh" "$w/data" "$w/interior"
(cd "$w/interior";shasum -a256 -c "$a/interior.sha256")
rm -r "$w/interior/bundle"
node "$v/verify.mjs"
for group in continental other; do
  # Regenerate station bundles from the original masked cache.
  bash "$v/cohort.sh" "$w/data" "$w/$group" "$group"
  bash "$v/native.sh" "$w/$group/data" "$w/$group/score.sql"
  (cd "$w/$group/data";shasum -a256 -c "$a/$group.sha256";cmp native.json "$a/$group.json";cmp counts.csv "$a/$group-counts.csv")
  rm -r "$w/$group/data/bundle"
done
rm -r "$w/data/bundle"
