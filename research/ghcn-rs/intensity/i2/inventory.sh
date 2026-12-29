#!/bin/bash
set -euo pipefail
export LC_ALL=C
base=https://opendata.dwd.de/climate_environment/CDC/observations_germany/climate
de=$base/1_minute/precipitation
mkdir -p "$1/dwd/info"
cd "$1/dwd"
function fetch_index(){
  if [[ ! -s $2 ]];then
    curl -fsSL --retry 4 "$1" -o "$2.tmp"
    mv "$2.tmp" "$2"
  fi
}
for y in {2019..2025}; do fetch_index "$de/historical/$y/" "$y.idx";done
fetch_index "$de/meta_data/" meta
fetch_index "$base/hourly/air_temperature/historical/" air.idx
awk -F'"' '/href="1minutenwerte_nieder_.*_hist.zip"/{print $2}' 20??.idx |sort >rain-files
awk -F'"' '/href="stundenwerte_TU_.*_hist.zip"/{print $2}' air.idx |sort >air-files
awk -F_ 'FILENAME==ARGV[1]{if ($4<=20190101 && $5>=20251231) a[$3]++;next}
{if ($3 in a) n[$3]++}END{for (s in n) if (n[s]==84 && a[s]==1)print s}' air-files rain-files |sort > candidates
while read -r id; do
  file=Meta_Daten_ein_min_rr_$id.zip
  if [[ ! -s info/$id.zip ]]; then
     echo "$de/meta_data/$file -o info/$id.zip"
  fi
done <candidates >meta-urls
if test -s meta-urls; then
 xargs -n 120 -P 8 curl --remove-on-error -fsSL --retry 4 <meta-urls
fi
while read -r id;do
  unzip -p "info/$id.zip" 'Metadaten_Geographie*txt' >"info/$id.geo"
  unzip -p "info/$id.zip" 'Metadaten_Geraete_Niederschlagshoehe*txt' >"info/$id.eq"
  unzip -p "info/$id.zip" 'Metadaten_Parameter*txt' >"info/$id.par"
done <candidates
