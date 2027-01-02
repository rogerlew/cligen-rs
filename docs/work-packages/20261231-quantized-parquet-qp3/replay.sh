#!/bin/bash
# Run privately from a checkout with the E2 and B5 releases present.
set -euo pipefail
umask 077
here=$(cd "$(dirname "$0")" && pwd)
pk=$(dirname "$here")
root=$(cd "$pk/../.." && pwd)
adapter=$root/research/cligen-build/hourly
manifest=$adapter/Cargo.toml
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$root/target/qp-bench"}
mkdir -p "$here/raw" "$CARGO_TARGET_DIR"
export CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
bin=$CARGO_TARGET_DIR/release/cligen-hourly-build
work=$(mktemp -d "$here/raw/replay.XXXXXXXX")
echo "Workspace $work"
cd "$work"
rustc -V | grep -Fx 'rustc 1.95.0 (59807616e 2026-04-14)'
export QP3_B5=$pk/20261230-cligen-build-b5/raw/build
export QP3_RECORDS=$pk/20261231-station-explorer-e2/raw/records
export QP3_CATALOG=$work/intake/catalog.json
export QP3_FIXTURE=$work/fixture
bash "$adapter/preflight.sh" "$work/intake"
cargo build --release --locked --manifest-path "$manifest"
cargo test --release --locked --manifest-path "$manifest" -- --include-ignored
shasum -a 256 "$bin" "$manifest" "$adapter/Cargo.lock" > tools.sha256
git -C "$root" rev-parse HEAD > revision.txt
git -C "$root" status --short > changes.txt
rustc -Vv > compiler.txt
timer=(-l)
if [[ $(uname -s) != Darwin ]]; then timer=(-v); fi
run_hourly() {
  /usr/bin/time "${timer[@]}" "$bin" "$2" --store "$work/$3" --threads "$4" \
    --b5 "$QP3_B5" --records "$QP3_RECORDS" --catalog "$QP3_CATALOG" > "$1.json" 2> "$1.time" ||
    { cat "$1.time" >&2; return 1; }
}
run_hourly plan plan distribution 10
test ! -e distribution
jq -e '.fits and .missing==1729' plan.json >/dev/null
run_hourly cold build distribution 10
run_hourly second build independent 7
node "$here/state.cjs" distribution > before.csv
run_hourly warm build distribution 10
node "$here/state.cjs" distribution > warm.csv
cmp before.csv warm.csv
run_hourly verify verify distribution 10
node "$here/state.cjs" distribution > verify.csv
cmp before.csv verify.csv
node "$here/audit.cjs"
for f in comparison.csv release.json; do cmp "$f" "$here/artifacts/$f"; done
echo "QP3 receipts match"
