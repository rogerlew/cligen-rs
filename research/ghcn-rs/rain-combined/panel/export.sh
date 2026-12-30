#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../../.."
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs
cd docs/work-packages/20261230-ghcn-rain-combined/raw
umask 077
test -d "$1"
mkdir "$1"/{bundle,scorer}
sed -n '/^fn chunk(/,/^}/p' "$src/../../rain-grading/model.rs" >code/examples/chunk.rs
cp "$src/export.rs" code/examples/
cargo run --manifest-path code/Cargo.toml --example export --locked --release -- "$1"
shasum -a256 "$1"/scorer/*.csv
