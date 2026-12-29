#!/bin/bash
# From the repository root. The optional destination must be new.
set -euo pipefail
export LC_ALL=C POLARS_MAX_THREADS=1
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/ghcn-rs}"
export PATH="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
pkg=$PWD/docs/work-packages/20261229-hourly-peaks-i1
src=$PWD/research/ghcn-rs
bin=$CARGO_TARGET_DIR/release/ghcn-storm-clock
mkdir -p "$pkg/raw"
run=${1:-"$pkg/raw/run-$(date -u +%Y%m%dT%H%M%SZ)-$$"}
mkdir "$run"
run=$(cd "$run" && pwd)
cargo test --locked --manifest-path "$src/Cargo.toml" --bin ghcn-storm-clock
cargo build --locked --release --manifest-path "$src/Cargo.toml" --bin ghcn-storm-clock
for mode in parallel single;do
  if [[ $mode = single ]];then
    RAYON_NUM_THREADS=1 "$bin" "$run/$mode"
  else
    "$bin" "$run/$mode"
  fi
  (
    cd "$run/$mode"
    shasum -a 256 -c "$pkg/artifacts/outputs.sha256"
    for file in reference hourly cumulative scores; do
      digest=$(shasum -a 256 "$file.parquet"|cut -d' ' -f1)
      printf '{"dataset":"%s","sha256":"%s","fixture":"I1","synthetic":true,"ticks_per_mm":360000,"start_utc":"2020-02-28T00:00:00Z","end_exclusive_utc":"2020-03-01T00:00:00Z","rows":6604,"sweep_rows":6600}\n' "$file" "$digest" > "$file.json"
    done
    duckdb -no-agent -csv -bail :memory: <"$src/intensity/i1/report.sql"
    for summary in "$pkg"/artifacts/*.csv;do cmp "$summary" "$(basename "$summary")";done
  )
done
diff -qr "$run/parallel" "$run/single"
echo "Verified identical fixture and summaries at $run"
