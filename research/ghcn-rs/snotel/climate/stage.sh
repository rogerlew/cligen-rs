#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
sn=$(dirname "$src")
mkdir model
cp -R "$sn"/{src,examples,Cargo.toml,Cargo.lock} model/
cd model
sed -i '' 's/^name = "ghcn-snotel"$/name = "snotel-climate"/' Cargo.toml Cargo.lock
cp "$src/project.rs" src/
cp "$sn/examples/wind.rs" examples/wind-policy.rs
cp "$sn/wind-db.sql" db.sql
cp "$sn/wind-policy.rs" policy.rs
cp "$sn/wind-hybrid.rs" hybrid.rs
printf '\n#[path = "policy.rs"]\npub(crate) mod policy;\n' >> hybrid.rs
patch -p1 < "$sn/wind-policy.patch"
cp examples/solar.rs examples/solar-grid.rs
patch examples/solar-grid.rs < "$sn/l-validation.patch"
patch examples/wind.rs < "$sn/n-validation.patch"
sed -i '' 's/count() == 100 \&\&/count() == 388 \&\&/;s/count() == 19$/count() == 65/' examples/solar-grid.rs
sed -i '' 's/count() == 113 \&\&/count() == 375 \&\&/;s/count() == 17);/count() == 67);/' examples/wind.rs
cp "$src/rain.rs" src/
patch -p1 < "$src/model.patch"
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --all-targets --locked
cargo build --release --locked --examples --bin snotel-climate
