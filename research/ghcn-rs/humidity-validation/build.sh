#!/bin/bash
set -euo pipefail
r=research/ghcn-rs
b=$1
: "${CARGO_TARGET_DIR:?Set absolute target directory}"
"$r/humidity-validation/prepare.sh" "$b"
(cd "$b";shasum -a256 -c "$OLDPWD/docs/work-packages/20261228-humidity-validation/artifacts/generated.sha256")
opts=(--release --manifest-path "$b/$r/Cargo.toml" --locked --bin ghcn-h10-air --bin ghcn-h10-policy)
cargo build "${opts[@]}"
cp "$CARGO_TARGET_DIR/release/ghcn-h10-air" "$b/air"
cp "$CARGO_TARGET_DIR/release/ghcn-h10-policy" "$b/moisture"
cargo clippy "${opts[@]}" -- -D warnings
cargo test "${opts[@]}"
