# Source from repository root.
set -euo pipefail
export LC_ALL=C POLARS_MAX_THREADS=1
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/ghcn-rs}"
if [[ $CARGO_TARGET_DIR != /* ]];then export CARGO_TARGET_DIR="$PWD/$CARGO_TARGET_DIR";fi
packages=$PWD/docs/work-packages
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
i2=$packages/20261229-hourly-peaks-i2
pkg=$packages/20261229-hourly-peaks-i6
art=$pkg/artifacts
src=$PWD/research/ghcn-rs
scripts=$src/intensity/i6
bin=$CARGO_TARGET_DIR/release/ghcn-storm-rain
fixture=${I2_FIXTURE:-"$i2/raw/fixture"}
run=${1:-"$pkg/raw/run"}
stage=$run/stage

verify_stage() {
  (cd "$stage"
   for file in us.csv de.csv events.csv; do cmp "$file" "$i2/artifacts/$file";done
   sed -E -n -e 's@  (hourly|reference)/dev/@  \1/@p' \
     -e 's@  hourly/(spatial|temporal|external)/@  \1/@p' "$i2/artifacts/paired.sha256" > ../staged.sha256
   test "$(wc -l <../staged.sha256)" -eq 400
   test "$(find . -name '*.parquet' | wc -l)" -eq 400
   shasum -a 256 -c ../staged.sha256 > ../staged.log)
}
