#!/bin/bash
# Independent verification. Run only after the forecast and code lock.
source research/ghcn-rs/intensity/i6/env.sh
shasum -a 256 -c "$art/freeze.sha256"
verify_stage
cmp "$run/forecasts.sha256" "$art/forecasts.sha256"
for mode in parallel serial;do
  (cd "$run/$mode"
   shasum -a 256 -c "$art/forecasts.sha256"
   duckdb -csv -bail < "$scripts/preflight.sql")
done
diff -qr "$run/parallel" "$run/serial"
cargo build --locked --release --manifest-path "$src/Cargo.toml" --bin ghcn-storm-rain
if [[ ${2:-} = --check-only ]];then
  echo "Verified without opening reserved references"
  exit 0
fi
test "$#" -le 1
# First access to reserved observations. No changes to forecasts or training.
grep -E '  reference/(spatial|temporal|external)/' "$i2/artifacts/paired.sha256" > "$run/reference.sha256"
test "$(wc -l < "$run/reference.sha256")" -eq 164
(cd "$fixture" && shasum -a 256 -c -) < "$run/reference.sha256" > "$run/reference.log"
export I6_REFERENCES="$fixture/reference"
for mode in parallel serial;do
  if [[ $mode = serial ]];then export RAYON_NUM_THREADS=1;fi
  "$bin" i6-score "$stage" "$run/$mode"
  (cd "$run/$mode"
   shasum -a 256 -c "$art/forecasts.sha256"
   duckdb -csv -bail < "$scripts/report.sql"
   shasum -a 256 */scores.parquet */bootstrap.csv > scores.sha256)
done
diff -qr "$run/parallel" "$run/serial"
echo "Verified $run/parallel"
