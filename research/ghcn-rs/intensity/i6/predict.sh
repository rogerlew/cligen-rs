#!/bin/bash
# First process. No test references in the staged predictor input.
source research/ghcn-rs/intensity/i6/env.sh
unset I6_REFERENCES
mkdir -p "$pkg/raw"
mkdir "$run"
mkdir "$stage"
cp "$i2/artifacts/"{us,de,events}.csv "$stage/"
for role in hourly reference;do
  mkdir "$stage/$role"
  cp "$fixture/$role/dev/"*.parquet "$stage/$role/"
done
for split in spatial temporal external;do
  mkdir "$stage/$split"
  cp "$fixture/hourly/$split/"*.parquet "$stage/$split/"
done
verify_stage
cargo build --locked --release --manifest-path "$src/Cargo.toml" --bin ghcn-storm-rain
for mode in parallel serial;do
  mkdir "$run/$mode"
  if [[ $mode = serial ]];then export RAYON_NUM_THREADS=1;fi
  "$bin" i6-predict "$stage" "$run/$mode"
done
diff -qr "$run/parallel" "$run/serial"
(cd "$run/parallel"
 shasum -a 256 */*.parquet > ../forecasts.sha256
 duckdb -csv -bail < "$scripts/preflight.sql")
cmp "$run/forecasts.sha256" "$art/forecasts.sha256"
echo "Forecasts verified in $run"
