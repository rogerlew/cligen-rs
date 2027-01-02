#!/bin/bash
# From cligen-rs root with the A7 caches and national v4 archive.
set -euo pipefail
root=$PWD
pk=$root/docs/work-packages
export PATH="$pk/20261226-ghcn/raw/hourly/national/bin:$PATH" POLARS_MAX_THREADS=1 LC_ALL=C
unset A8_TRACE
wp=$pk/20261230-station-alpha-a8
raw=$wp/raw
src=$root/research/ghcn-rs/intensity/a8
shasum -a256 --quiet -c "$wp/artifacts/protocol.sha256"
shasum -a256 --quiet -c "$wp/artifacts/config.sha256"
bash "$src/inputs.sh"
(cd "$raw";shasum -a256 --quiet -c ../artifacts/inputs.sha256)
(cd "$src/../a1"
 export CARGO_TARGET_DIR=$root/target
 cargo fmt --check
 cargo clippy --release --locked --all-targets -- -D warnings
 cargo test --release --locked
 cargo build --release --locked --bin a8)
export CARGO_TARGET_DIR=$root/target/ghcn-rs
rustfmt --edition 2024 --check research/ghcn-rs/src/bin/ghcn-alpha-a2.rs "$src/bootstrap.rs"
args=(--locked --release --manifest-path research/ghcn-rs/Cargo.toml --bin ghcn-alpha-a2)
cargo test "${args[@]}"
cargo clippy "${args[@]}" -- -D warnings
cargo build "${args[@]}"
rustc -O --edition 2024 "$src/bootstrap.rs" -o "$raw/resample"
cd "$raw"
time "$root/target/release/a8" generate >generate.log 2>&1
cat run/*.qc >qc.tmp
time "$CARGO_TARGET_DIR/release/ghcn-alpha-a2" --profile-transfer >profile.log 2>&1
for f in dispersion.parquet displays.samples support.csv folds.csv;do cmp "$f" "$pk/20261230-station-alpha-a7/raw/$f";done
shasum -a256 --quiet -c ../artifacts/draws.sha256
while read -r sha id; do
 test "$(cat draw/$id-*.obs draw/$id-*.gen | shasum -a256 | cut -d" " -f1)" = "$sha"
done < ../artifacts/streams.sha256
time "$root/target/release/a8" evaluate > evaluate.log 2>&1
duckdb -csv < "$src/load.sql" >load.log
duckdb -csv < "$src/score.sql" >score.log
./resample <pairs.csv >comparisons.csv
for f in ../artifacts/*.csv;do cmp "$f" "$(basename "$f")";done
node "$src/report.cjs" >report.html
cmp report.html ../report.html
