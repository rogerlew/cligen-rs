#!/usr/bin/env bash
# From cligen-rs. Arguments: pinned clean Forest checkout and a fresh run directory.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
forest=$(cd "${1:?Forest checkout}" && pwd)
test "$(git -C "$forest" rev-parse HEAD)" = 45e406fc72e142d80d8072e95c5e7e92e6f748bb
test -z "$(git -C "$forest" status --porcelain --untracked-files=no)"
mkdir "${2:?new output directory}"
out=$(cd "$2" && pwd)
export PATH="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
mkdir -p "${CARGO_TARGET_DIR:-$out/target}"
target=$(cd "${CARGO_TARGET_DIR:-$out/target}" && pwd)
(cd "$forest"; CARGO_TARGET_DIR="$target" cargo build --locked --release)
bin="$target/release/wepp-forest-rs"
rustc --edition 2021 -O "$here/pilot.rs" -o "$out/pilot"
"$out/pilot" "$forest" "$bin" "$out/field"
cd "$out/field"
duckdb -init /dev/null -bail :memory: < "$here/score.sql"
{
  echo 'seq,arm,bytes,zstd_bytes'
  for seq in {0..7}; do
    for arm in hour exact mask q4 q8; do
      file="$seq/$arm.bin"
      zstd -3 -q "$file" -o "$file.zst"
      zstd -dq -c "$file.zst" | cmp - "$file"
      raw=$(wc -c < "$file")
      packed=$(wc -c < "$file.zst")
      (( raw > 0 && packed > 0 ))
      printf '%s,%s,%d,%d\n' "$seq" "$arm" "$raw" "$packed"
    done
  done
} > sizes.csv
