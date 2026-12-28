#!/bin/bash
set -euo pipefail
d=docs/work-packages
raw=$PWD/$d/20261228-solar-validation/raw
mask=$PWD/$d/20261226-ghcn/raw/hourly/national/mask-1397b0e217b4e086
mkdir -p "$raw"
for y in 2015 2016 2017 2018; do
  test -s "$raw/$y.index" || curl -fsSL --retry 3 "https://www.ncei.noaa.gov/pub/data/uscrn/products/hourly02/$y/" -o "$raw/$y.index"
done
for role in dev test;do
  for f in "$mask/$role"/USW*;do echo "${f##*/} $role";done
done > "$raw/roles"
awk 'NR==FNR{a[$1]=$2;next} $1 in a&&/CRN/{name=substr($0,39,33);sub(/ +$/,"",name);gsub(/ /,"_",name);print $1,a[$1],name,$2,$3}' "$raw/roles" "$d/20261226-ghcn/raw/ghcnd-stations.txt" >"$raw/all"
cut -d, -f1 "$d/20261228-ghcnh-imputation/artifacts/regional-sites.csv" "$d"/20261228-{temperature-validation,humidity-validation,h11,h12,h13}/artifacts/sites.csv |LC_ALL=C sort -u >"$raw/retired"
awk 'NR==FNR{a[$1];next} !($1 in a)' "$raw/retired" "$raw/all" > "$raw/candidates"
while read -r id role slug lat lon;do
  name=$(sed -n 's/^.*href="CRNH0203-2015-\([^"]*\)\.txt".*/\1/p' "$raw/2015.index" | grep -ixF "$slug" || true)
  [[ -n "$name" ]] || continue
  for y in 2016 2017 2018;do
    grep -qF "CRNH0203-$y-$name.txt" "$raw/$y.index" || continue 2
  done
  awk -F, '$2<333128 && $2+$3>306824{n++}END{exit !n}' "$mask/$role/$id/blocks.csv" || continue
  echo "$id $name $role $lat $lon"
done < "$raw/candidates" >"$raw/targets"
