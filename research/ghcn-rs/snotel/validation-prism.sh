#!/bin/bash
# Reuse the development PRISM download, adding only the missing site and year panels.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../.." && pwd)
export PATH="$root/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH" LC_ALL=C
for group in time station;do
 dir="$root/docs/work-packages/20261229-snotel-validation/raw/prism/$group"
 if [[ ! -s "$dir/precip.json" || ! -s "$dir/precip.parquet" ]];then
   bash "$src/prism-fetch.sh" "$group"
   (cd "$dir"; bash "$src/prism-pack.sh" "$group")
 fi
 test "$(shasum -a256 "$dir/precip.parquet" | cut -d' ' -f1)" = "$(jq -er .sha256 "$dir/precip.json")"
done
