#!/bin/bash
set -euo pipefail
umask 077
here=$(cd "$(dirname "$0")" && pwd)
expected=$(jq -er .release_id "$here/../20261231-quantized-parquet-qp3/artifacts/release.json")
app=$1
release=$2
db=$3
out=$4
mkdir "$out"
cd "$out"
sites=(GHCN/USW00000209 GHCN/USW00093729 SNOTEL/2170:NV:SNTL SNOTEL/911:WA:SNTL)
"$app" "$release" "$expected" daily > daily.json
for site in "${sites[@]}"; do
  "$app" "$release" "$expected" hours 0 500000 "$site"
done > separate.jsonl
"$app" "$release" "$expected" hours 0 500000 "${sites[@]}" > aligned.jsonl
for name in separate aligned; do
  "$db" -init /dev/null -bail :memory: "COPY (FROM read_ndjson('$name.jsonl', sample_size=-1)) TO '$name.parquet' (COMPRESSION ZSTD)"
  rm "$name.jsonl"
done
# A clipped request across local midnight on leap day must be a subset.
"$app" "$release" "$expected" hours 439710 439740 "${sites[@]}" > clip.jsonl
# Reject empty intersections, repeated identities and a wrong catalog pin.
reject() {
  if "$app" "$@" > negative.out 2> negative.log; then exit 1; fi
  test ! -s negative.out
}
reject "$release" "$expected" hours 0 1 "${sites[@]}"
reject "$release" "$expected" hours 0 500000 "${sites[0]}" "${sites[0]}"
reject "$release" "$expected" hours 0 500000 GHCN/unknown
reject "$release" "$(printf '%064d' 0)" daily
# A modified station with the expected length must fail before the first step.
mkdir -p damaged/stations
cp "$release/catalog.json" damaged/
key=stations/GHCN-USW00000209.parquet
cp "$release/$key" "damaged/$key"
chmod u+w "damaged/$key"
printf X | dd of="damaged/$key" conv=notrunc bs=1 count=1 2>/dev/null
reject damaged "$expected" hours 0 500000 "${sites[0]}"
grep -q 'digest mismatch' negative.log
echo 'Consumer extraction and rejections passed'
