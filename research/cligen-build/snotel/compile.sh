#!/bin/bash
# Run from the repository root. Only source, pinned gates and cached tools are used.
set -euo pipefail
[[ $1 == /* ]]
dest=$1
mkdir "$dest"
work=$(mktemp -d "$PWD/target/snotel-tools.XXXXXXXX")
g=$PWD/research/ghcn-rs
sn=$g/snotel
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs CARGO_NET_OFFLINE=true
mkdir "$dest/tools"
ln -s "$g/src" "$work/src"
(cd "$work"; bash "$sn/climate/stage.sh")
cargo test --release --locked --manifest-path "$sn/Cargo.toml" --bin ghcn-snotel --example porter
cargo build --release --locked --manifest-path "$sn/Cargo.toml" --bin ghcn-snotel --example porter
cargo test --release --locked --manifest-path "$g/Cargo.toml" --bin ghcn-snotel-i7
cargo build --release --locked --manifest-path "$g/Cargo.toml" --bin ghcn-snotel-i7
cp "$CARGO_TARGET_DIR"/release/{ghcn-snotel,ghcn-snotel-i7,snotel-climate} "$dest/tools/"
cp "$CARGO_TARGET_DIR"/release/examples/{porter,s8,humidity,wind-policy,solar} "$dest/tools/"
cp "${CLIGEN_BUILD_DUCKDB:-$(command -v duckdb)}" "$dest/tools/duckdb"
bash research/cligen-build/snotel/recipes.sh "$dest"
