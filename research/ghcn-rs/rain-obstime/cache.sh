#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs
cd docs/work-packages/20261230-ghcn-rain-obstime/raw
cp prior/code/Cargo.{toml,lock} code/
cp "$src/cache.rs" code/examples/
cargo run --release --locked --manifest-path code/Cargo.toml --example cache
# Remove this package's temporary transports only after checking the cache and both hashes.
while read -r id; do
 if [[ -f transport/$id.csv.gz ]];then
  printf '%s  transport/%s.csv.gz\n' "$(sed -E 's/.*"gzip_sha256":"([a-f0-9]{64})".*/\1/' "cache/$id.json")" "$id"
 fi
done < ids > transport.sha
if [[ -s transport.sha ]];then
 shasum -a 256 -c --quiet transport.sha
 cut -d' ' -f3 transport.sha | xargs -n 64 rm --
fi
