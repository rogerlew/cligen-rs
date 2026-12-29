#!/bin/bash
# Run from the repository root. All inputs are from development.
set -euo pipefail
export LC_ALL=C POLARS_MAX_THREADS=1
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/ghcn-rs}"
if [[ $CARGO_TARGET_DIR != /* ]]; then export CARGO_TARGET_DIR="$PWD/$CARGO_TARGET_DIR"; fi
packages=$PWD/docs/work-packages
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
i2=$packages/20261229-hourly-peaks-i2/artifacts
i3=$packages/20261229-hourly-peaks-i3/artifacts
continuity=$packages/20261229-storm-continuity
pkg=$packages/20261229-burst-rate
src=$PWD/research/ghcn-rs
sql=$src/intensity/rate
bin=$CARGO_TARGET_DIR/release/ghcn-storm-continuity
input=${CONTINUITY_RUN:-$continuity/raw/verified}
input=$(cd "$input" && pwd)
mkdir -p "$pkg/raw"
run=${1:-"$pkg/raw/run-$(date -u +%Y%m%dT%H%M%SZ)-$$"}
mkdir "$run"
run=$(cd "$run" && pwd)
(
  cd "$input/stage"
  cmp us.csv "$i2/us.csv"
  cmp events.csv "$i2/events.csv"
  sed -E -n 's@  (hourly|reference)/dev/@  \1/@p' "$i2/paired.sha256" > "$run/stage.sha256"
  test "$(wc -l < "$run/stage.sha256")" -eq 236
  shasum -a 256 -c "$run/stage.sha256" > "$run/stage.log"
)
(
  cd "$input"
  shasum -a 256 -c "$i3/outputs.sha256"
  shasum -a 256 -c "$continuity/artifacts/cache.sha256"
  cd parallel
  shasum -a 256 -c "$continuity/artifacts/output.sha256"
)
cargo build --locked --release --manifest-path "$src/Cargo.toml" --bin ghcn-storm-continuity
"$bin" "$input" "$run/control"
cmp "$run/control/predictions.parquet" "$input/parallel/predictions.parquet"
cmp "$run/control/folds.csv" "$continuity/artifacts/folds.csv"
cmp "$run/control/bootstrap.csv" "$continuity/artifacts/bootstrap.csv"
for mode in parallel serial; do
  if [[ $mode = serial ]]; then export RAYON_NUM_THREADS=1; fi
  "$bin" "$input" "$run/$mode" --rate
  (
    cd "$run/$mode"
    ln -s ../control/predictions.parquet .
    ln -s "$input/inputs.parquet" "$input/scores.parquet" .
    shasum -a 256 -c "$pkg/artifacts/output.sha256"
    digest=$(cut -d' ' -f1 "$pkg/artifacts/output.sha256")
    printf '{"dataset":"rate.parquet","sha256":"%s","split":"dev","epoch_utc":"2019-01-01","hours":35016,"pairs":2761,"training_clocks":[1,12],"seed":20261229,"rate_unit":"mm/h","crps_unit":"mm/h","ratio_step":0.005,"tail_above_mm_h":28}\n' "$digest" >rate.json
    duckdb -csv -bail < "$sql/report.sql"
    for receipt in "$pkg/artifacts/"*.csv; do cmp "$receipt" "$(basename "$receipt")"; done
  )
done
diff -qr "$run/parallel" "$run/serial"
echo "Verified $run"
