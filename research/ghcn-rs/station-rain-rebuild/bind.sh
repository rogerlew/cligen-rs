#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
rs=$(cd "$src/.." && pwd)
cd "$rs/../.."
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs
cd "${B3_RAIN:-docs/work-packages/20261230-ghcn-rain-rebuild/raw}"
mkdir -p code/src/bin
sed '/^\[\[bin\]\]/,$d' weather/code/Cargo.toml > code/Cargo.toml
cp weather/code/Cargo.lock code/
cp "$rs/src/bin/ghcn-storm-rain/model.rs" code/src/
sed -e 's@ghcn-storm-rain/model.rs@../model.rs@' -e 's/sites.len() == 139/sites.len() == 19/' \
 -e '/^    let code = 1_000_000/,/parse::<u64>()?;/c\
    let code = 2_000_000 + s.station.strip_prefix("USW").context("NOAA ID")?.parse::<u64>()?;
' "$rs/src/bin/ghcn-snotel-i7.rs" >code/src/bin/archive-i7.rs
sed 's/== 1061/== 42/' "$rs/rain-obstime/cache.rs" > code/src/bin/archive-cache.rs
{
 echo 'use anyhow::{Context,Result,ensure,bail};use polars_core::prelude::*;use polars_io::prelude::*;use rayon::prelude::*;use std::{fs::File,collections::BTreeMap};'
 sed -n '1,6p;/^struct Weather {/,/^}/p' weather/code/src/storm_kernel.rs
 sed -n '/^fn spike(/,/^}/p' weather/code/src/rain.rs
 sed -n '15,44p;46,50p;52,74p;84,86p;88,/^fn chunk(/{ /^fn chunk(/!p; }' "$rs/rain-grading/model.rs"
 sed -n '/^fn sum(/,/^fn copy_visible(/{ /^fn copy_visible(/!p; }' "$rs/rain-fallback/fallback.rs"
 sed -n '1,/^fn run(/{ /^fn run(/!p; }' "$rs/rain-local/model.rs" |sed '/^const MODELS:/d;/^const WIDTHS:/d;/^include!/d'
 sed -n '/^fn constrain(/,/^}/p' "$rs/rain-grading/model.rs"
 sed -n '/^fn controls(/,/^fn run(/{ /^fn run(/!p; };/^#\[test\]/,$p' "$rs/rain-combined/model.rs" |sed 's/== 1496/== 1077/'
 sed -n '/^type Daily/,/^fn run(/{ /^fn run(/!p; };/^#\[test\]/,$p' "$rs/rain-obstime/obstime.rs"
} >code/src/kernels.rs
cp "$src/precip.rs" code/src/bin/archive-rain.rs
cargo build --manifest-path code/Cargo.toml --release --locked --bins
cargo test --manifest-path code/Cargo.toml --release --locked --bins
