#!/bin/bash
# Internal build on a preflighted working directory. QC and publication belong to the caller.
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../.." && pwd)
packages="$root/docs/work-packages"
art="$packages/20261229-snotel-wind-hybrid/artifacts"
wa="$packages/20261229-snotel-wind/artifacts"
export PATH="$packages/20261226-ghcn/raw/hourly/national/bin:$PATH" LC_ALL=C
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$root/target/ghcn-rs"} CARGO_BUILD_JOBS=3
mkdir -p "$CARGO_TARGET_DIR"
CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
guard() { bash "$src/temperature-guard.sh" "$@"; }
(cd "$root";shasum -a256 -c "$wa/freeze.sha256" >/dev/null;shasum -a256 -c "$art/freeze.sha256" >/dev/null)
[[ ! -e policy.duckdb && ! -L policy.duckdb && ! -e filled ]] || exit 1
mkdir model
mkdir -p model/examples
sed 's/^name = "ghcn-snotel"$/name = "ghcn-wind-policy"/' "$src/Cargo.toml" > model/Cargo.toml
sed 's/^name = "ghcn-snotel"$/name = "ghcn-wind-policy"/' "$src/Cargo.lock" > model/Cargo.lock
cp "$src/examples/wind.rs" model/examples/wind-policy.rs
cp "$src/wind-db.sql" model/db.sql
cp "$src/wind-policy.rs" model/policy.rs
cp "$src/wind-hybrid.rs" model/hybrid.rs
printf '\n#[path = "policy.rs"]\npub(crate) mod policy;\n' >> model/hybrid.rs
(cd model
 patch -p1 < "$src/wind-policy.patch"
 cargo fmt --check
 cargo test --locked --example wind-policy
 cargo build --release --locked --example wind-policy)
exe="$CARGO_TARGET_DIR/release/examples/wind-policy"
mkdir -p reports
[[ ! -e reports/policy.txt && ! -L reports/policy.txt ]] || exit 1
printf '2 4 2\n' > reports/policy.txt
cmp reports/policy.txt "$wa/policy.txt"
time guard "$exe" fill
guard duckdb -list policy.duckdb < model/db.sql
