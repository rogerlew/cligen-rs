#!/bin/bash
set -euo pipefail
export LC_ALL=C
export base=https://www.ncei.noaa.gov/pub/data/uscrn/products/subhourly01
mkdir -p "$1/noaa"
cd "$1/noaa"
if [[ ! -s stations.tsv ]]; then
  curl -fsSL --retry 4 "$base/../stations.tsv" -o stations.tmp
  mv stations.tmp stations.tsv
fi
for y in {2019..2025}; do
  if [[ ! -s $y.idx ]]; then
    curl -fsSL --retry 4 "$base/$y/" -o "$y.tmp"
    mv "$y.tmp" "$y.idx"
  fi
  awk -F'"' -v y="$y" '/href="CRNS0101-05-/{name=$2;getline;getline;gsub(/<[^>]+>/,"");print y,name,$0}' "$y.idx"
done >manifest
xargs -n3 -P "${JOBS:-10}" bash -c '
  set -euo pipefail
  [[ $2 =~ ^CRNS0101-05-$1-[A-Za-z0-9_.+-]+\.txt$ && $3 =~ ^[0-9]+$ ]] || exit 12
  if [[ ! -s $2.gz ]]; then
    curl -fsSL --max-time 180 --retry 4 --retry-all-errors "$base/$1/$2" -o "$2.tmp"
    test "$(wc -c < "$2.tmp")" -eq "$3" || { echo "length $2"; exit 1; }
    gzip -1nc "$2.tmp" >"$2.gz.part"
    mv "$2.gz.part" "$2.gz"
    rm "$2.tmp"
  fi
' _ <manifest
