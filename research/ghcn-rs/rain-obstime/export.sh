#!/bin/bash
# Private input staging only. Independent gate owns the new disposable root.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs
cd docs/work-packages/20261230-ghcn-rain-obstime/raw
umask 077
test -d "$1"
mkdir "$1"/{bundle,scorer}
sed -n '/^fn chunk(/,/^}/p' "$src/../rain-grading/model.rs" >code/examples/chunk.rs
sed 's|frame("inputs")|frame("prior/inputs")|;s|frame("keys")|frame("prior/keys")|;s/frame("out")/frame("timed")/;s/column("D5")/column("O5")/;s/println!("{count} answers");/ensure!(count==81560);/' "$src/../rain-combined/panel/export.rs" > code/examples/export_clock.rs
cargo run --manifest-path code/Cargo.toml --example export_clock --locked --release -- "$1"
shasum -a256 "$1"/scorer/*.csv
