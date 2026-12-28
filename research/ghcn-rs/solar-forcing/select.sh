#!/bin/bash
set -euo pipefail
d=docs/work-packages
raw=$PWD/$d/20261228-solar-forcing/raw
mask=$PWD/$d/20261226-ghcn/raw/hourly/national/mask-1397b0e217b4e086
mkdir -p "$raw/era"
for y in 2019 2020 2021 2022;do
  test -s "$raw/$y.index" || curl -fsSL --retry 3 "https://www.ncei.noaa.gov/pub/data/uscrn/products/hourly02/$y/" -o "$raw/$y.index"
done
for f in "$mask"/{dev,test}/USW*;do echo "${f##*/}";done > "$raw/ids"
awk 'NR==FNR{a[$1];next} $1 in a&&/CRN/{name=substr($0,39,33);sub(/ +$/,"",name);gsub(/ /,"_",name);print $1,name,$2,$3}' "$raw/ids" "$d/20261226-ghcn/raw/ghcnd-stations.txt" >"$raw/catalog"
while read -r id slug lat lon;do
  name=$(sed -n 's/^.*href="CRNH0203-2019-\([^"]*\)\.txt".*/\1/p' "$raw/2019.index" | grep -ixF "$slug" || true)
  [[ -n "$name" ]] || continue
  for y in 2020 2021 2022;do
    grep -qF "CRNH0203-$y-$name.txt" "$raw/$y.index" || continue 2
  done
  echo "$id $name $lat $lon"
done < "$raw/catalog" >"$raw/stations"
awk '{print $1,$3,$4}' "$raw/stations" >"$raw/era/points"
