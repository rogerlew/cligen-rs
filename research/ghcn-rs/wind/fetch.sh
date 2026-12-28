#!/bin/bash
# Optional external data transport. No Node runtime in training or inference.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$1/met"
cp "$src/receive.mjs" .
npm install --ignore-scripts --no-audit --no-fund --save-exact @openmeteo/file-reader@0.0.21
for a in u v;do
 for c in year_2019 year_2020 year_2021 chunk_904;do echo "$a $c";done
done | xargs -n2 -P8 node receive.mjs
