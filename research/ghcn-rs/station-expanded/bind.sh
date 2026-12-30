#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs
raw=${B3_WEATHER:-$PWD/docs/work-packages/20261230-ghcn-multivariate/raw}
bash "$src/../station-national/bind.sh" "$raw/code"
cd "$raw/code/src"
sed -i '' -e 's/73c914ff52b4dbaffa69bbc47b0747492c1fa418e4d723bb01bd46b51fa03fad/9122a805f205c25a864333924243a78e15d94eefbd77974e79cb7695a9b3fb20/' \
 -e 's/39857321/213529709/' main.rs
sed -i '' 's/files.len() == 119/files.len() == 141/;s/== 2462/== 2872/' solar.rs
sed -i '' 's/ghcn-national-climate/ghcn-expanded/' ../Cargo.toml
sed -i '' '/^pub(super) fn run(targets:/,$d' wind.rs
cat "$src/wind-batches.rs" >> wind.rs
cp "$src"/{reviewed.rs,sensor-review.csv} .
sed -i '' '/^    screen(\&mut o, \&t);/i\
    reviewed::exclude(id, s.lo, "temperature", \&mut o.t);\
    reviewed::exclude(id, s.lo, "relative_humidity", \&mut o.rh);\
    reviewed::exclude(id, s.lo, "dew_point_temperature", \&mut o.td);
' moist.rs
sed -i '' '/^pub(super) fn panel(/,/^}/s/return Ok(v);/reviewed::exclude(\&e.id, s.lo, field_name, \&mut v); return Ok(v);/' inputs.rs
grep -q 'reviewed::exclude' inputs.rs
grep -q 'reviewed::exclude' moist.rs
sed -i '' -e '/^mod inputs;/a\
mod reviewed;
' -e '/Some("thermal") => {/i\
        Some("refit") => {\
            inputs::prepare_daily()?;\
            fs::create_dir_all("thermal")?;\
            reviewed::refit(\&sites)\
        }
' main.rs
# The national PRISM table is shared, in memory, across all target threads.
sed -i '' -e '/^pub(super) fn prism(/i\
static DAILY: std::sync::OnceLock<(DataFrame,DataFrame)> = std::sync::OnceLock::new();\
pub(super) fn prepare_daily()->Result<()> {\
    ensure!(DAILY.set((frame("prism/grid.parquet")?, frame("tail.parquet")?)).is_ok());\
    Ok(())\
}
' -e '/let df = frame("prism\/grid.parquet")/c\
    let (df,tail) = DAILY.get().context("daily grid")?;
' -e '/let tail = frame("tail.parquet")/d' inputs.rs
sed -i '' '/let (df,tail)/,$s/&df,/df,/g; /let (df,tail)/,$s/&tail,/tail,/g' inputs.rs
sed -i '' '/Some("thermal") => {/a\
            inputs::prepare_daily()?;
' main.rs
rustfmt --edition 2024 --config skip_children=true main.rs inputs.rs wind.rs
cargo test --manifest-path ../Cargo.toml --release --locked
cargo build --manifest-path ../Cargo.toml --release --locked
