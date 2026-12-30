#!/bin/bash
set -euo pipefail
pkg=$PWD/docs/work-packages/20261230-station-alpha-a3
previous=$PWD/docs/work-packages/20261230-station-alpha-a2
mkdir -p "$pkg/raw"
bash research/ghcn-rs/intensity/a2/preflight.sh
(cd "$previous/raw" && shasum -a256 -c "$pkg/artifacts/region.sha256")
for file in days.parquet baseline.parquet requests.parquet; do
    ln -sf "$previous/raw/$file" "$pkg/raw/$file"
done
ln -sf "$previous/raw/curves.parquet" "$pkg/raw/region.parquet"
