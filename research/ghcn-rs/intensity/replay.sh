#!/bin/bash
# From the repository root. Set RAYON_NUM_THREADS to override machine parallelism.
set -euo pipefail
export LC_ALL=C
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/ghcn-rs}"
export PATH="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
src=$PWD/research/ghcn-rs/intensity
pkg=$PWD/docs/work-packages/20261229-hourly-peaks
dest=${1:-"$pkg/raw"}
cargo test --locked --manifest-path "$src/../Cargo.toml" --bin ghcn-intensity
cargo build --release --locked --manifest-path "$src/../Cargo.toml" --bin ghcn-intensity
bash "$src/stage.sh" "$dest"
cd "$dest"
cmp inputs.sha256 "$pkg/artifacts/inputs.sha256"
"$CARGO_TARGET_DIR/release/ghcn-intensity" "$PWD"
duckdb -no-agent -csv -bail :memory: <"$src/report.sql" >checks.log
for file in factors i0 features holdouts;do
  digest=$(shasum -a 256 "$file.parquet" |cut -c1-64)
  printf '{"dataset":"%s","sha256":"%s","protocol":"20261229-hourly-peaks","labels":"Fullhart 2021 Eq.5 60 min, not observations","window":"1996-2025","rain":"masked development only","source_checksums":"inputs.sha256"}\n' "$file" "$digest" >"$file.json"
done
shasum -a 256 factors.parquet i0.parquet features.parquet holdouts.parquet > outputs.sha256
for name in coverage.csv support.csv scores.csv by-fold.csv sensitivity.csv outputs.sha256;do
  cmp "$name" "$pkg/artifacts/$name"
done
rm stations.csv offsets.csv selected.csv lookup.csv features.csv months.csv folds.csv
cat scores.csv
