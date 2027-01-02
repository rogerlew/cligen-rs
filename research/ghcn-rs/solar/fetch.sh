#!/bin/bash
set -euo pipefail
dir=$1/noaa
mkdir -p "$dir"
export dir
for y in 2019 2020 2021 2022; do
  awk -v y="$y" '{print y,$2}' "$(dirname "$0")/stations"
done | xargs -n2 -P6 bash -ec '
  name=CRNH0203-$1-$2.txt
  test -s "$dir/$name" && exit 0
  curl -fsSL --retry 3 --max-time 90 "https://www.ncei.noaa.gov/pub/data/uscrn/products/hourly02/$1/$name" -o "$dir/$name.tmp"
  mv "$dir/$name.tmp" "$dir/$name"
' _
