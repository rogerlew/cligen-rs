#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs POLARS_MAX_THREADS=1 RAYON_NUM_THREADS=7
cd docs/work-packages/20261230-ghcn-multivariate/raw
mkdir -p parity
cd parity
for f in grid sites.csv station-records.csv vectors obs screen edges.csv dem prism tail.parquet;do ln -sfn "../national/$f" .;done
mkdir -p code
cp -R ../code/src code/
# The frozen national run predates the manual station exclusions.
head -1 ../code/src/sensor-review.csv >code/src/sensor-review.csv
cp ../code/Cargo.{toml,lock} code/
sed -i '' 's/ghcn-expanded/ghcn-parity/' code/Cargo.toml
sed -i '' -e 's/9122a805f205c25a864333924243a78e15d94eefbd77974e79cb7695a9b3fb20/73c914ff52b4dbaffa69bbc47b0747492c1fa418e4d723bb01bd46b51fa03fad/' -e 's/213529709/39857321/' code/src/main.rs
for step in wind thermal;do
 cargo run --release --manifest-path code/Cargo.toml --locked --bin ghcn-parity -- "$step"
 for file in "$step"/*.parquet;do cmp "$file" "../national/$file";done
 test "$(ls "$step"/*.parquet|wc -l)" -eq 202
 echo "$step matched"
done
