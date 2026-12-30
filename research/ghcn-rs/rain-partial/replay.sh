#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs
raw=$PWD/docs/work-packages/20261230-ghcn-rain-partial/raw
bash "$src/init.sh"
cp "$src/bootstrap.rs" "$raw/code/examples/"
cargo test --manifest-path "$raw/code/Cargo.toml" --locked --release --example bootstrap
cargo build --manifest-path "$raw/code/Cargo.toml" --locked --release --example bootstrap
for phase in dev validation midnight;do
 for task in fit score report;do bash "$src/$task.sh" "$phase";done
 if [[ "$phase" == dev ]];then
   [[ $(sed -n '2s/,.*//p' "$raw/../artifacts/dev-ratios.csv") == C2 ]]
 else
   (cd "$raw/$phase" && "$CARGO_TARGET_DIR/release/examples/bootstrap" > "../../artifacts/$phase-paired.csv")
 fi
done
