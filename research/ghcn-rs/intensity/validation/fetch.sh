#!/bin/bash
set -euo pipefail
export LC_ALL=C
pkg=$PWD/docs/work-packages/20261229-rate-validation
export base=https://www.ncei.noaa.gov/pub/data/uscrn/products/subhourly01/2018
mkdir -p "$pkg/raw/noaa"
cd "$pkg/raw/noaa"
awk '$3>0' "$pkg/artifacts/roster.txt" | xargs -n3 -P "${JOBS:-8}" bash -c '
  set -euo pipefail
  [[ $1 =~ ^CRNS0101-05-2018-[A-Za-z0-9_.+-]+\.txt$ && $3 =~ ^[0-9]+$ ]]
  if [[ ! -s $1.gz ]]; then
    curl -fsSL --retry 3 --max-time 180 "$base/$1" -o "$1.tmp"
    test "$(wc -c < "$1.tmp")" -eq "$3"
    gzip -1nc "$1.tmp" >"$1.part"
    mv "$1.part" "$1.gz"
    rm "$1.tmp"
  fi
' _
if [[ -f $pkg/artifacts/sources.sha256 ]]; then
  shasum -a 256 -c "$pkg/artifacts/sources.sha256" > ../downloads.log
fi
