#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export CARGO_TARGET_DIR="$PWD/target/ghcn-rs"
cd docs/work-packages/20261230-ghcn-rain-grading/raw
cp "$src/model.rs" code/examples/
{
 echo 'fn draw(id:&str,lo:usize,mut x:Vec<f64>,weather:&[Weather])->Result<Vec<f64>>{'
 sed -n '47,84p' code/src/rain.rs | sed 's/zip(\&weather)/zip(weather)/;s/\&x, \&weather/\&x, weather/;s/|| id.clone()/|| id.to_owned()/;s/(p, reverse)/(_, reverse)/;s/s.len()/x.len()/;s/s.lo + i/lo + i/'
 echo 'Ok(x)}'
} >code/examples/draw.rs
cargo test --release --locked --manifest-path code/Cargo.toml --example model
cargo run --release --locked --manifest-path code/Cargo.toml --example model > status.csv
