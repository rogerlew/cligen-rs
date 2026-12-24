#!/bin/bash
# Run from the repository root with the WEPPpy repository as argument.
set -euo pipefail
d=$(dirname "$0")
t="$PWD/target/study"
umask 077
mkdir -p "$t/provider"
rev=5cadfcc7e043dbe95c93381aa0b4c00e4d65f077
for f in _bulk_protocol _bulk_transport; do
    git -C "$1" show "$rev:wepppy/climates/prism/$f.py" > "$t/provider/$f.py"
done
git -C "$1" show "$rev:wepppy/climates/gridmet/thredds.py" |
    sed '/from .acquisition import/c\from builtins import ValueError as GridMetPayloadError, ValueError as GridMetAcquisitionError' > "$t/provider/thredds.py"
cargo build --locked --lib -p cligen
sed -n '/^fn solar_rmx(/,/^}/p' crates/cligen/src/daily.rs > "$t/solar.rs"
sed -n '/^fn saturation(/,/^}/p' crates/cligen/src/observed_parquet/humidity.rs > "$t/pressure.rs"
libm=(target/debug/deps/liblibm-*.rlib)
test "${#libm[@]}" = 1
SOLAR_RS="$t/solar.rs" PRESSURE_RS="$t/pressure.rs" rustc --edition 2021 "$d/kernel.rs" \
    --extern cligen=target/debug/libcligen.rlib --extern libm="${libm[0]}" \
    -L dependency=target/debug/deps -o "$t/kernel"
