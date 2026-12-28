#!/bin/bash
# From the repository root with the annual development fixture, GDAL and DuckDB on PATH.
set -eu
r=$PWD/research/ghcn-rs
p=$PWD/docs/work-packages/20261228-ghcnh-imputation
h=$PWD/docs/work-packages/20261226-ghcn/raw
a=$p/artifacts
fx=$p/raw/final
t=$p/raw/temperature
dest=$fx/inputs/temperature-v1
mkdir -p "$t"/{prism,era} "$dest"
cd "$t"
LC_ALL=C awk -F, -f "$r/temperature-edges.awk" "$a/regional-sites.csv" "$h/hourly/ghcnh-station-list.txt" "$fx/inputs/graph.csv" >edges.csv
awk -F, 'NR>1{print $2,$4,$5}' edges.csv | LC_ALL=C sort -u >donors
awk -F, 'NR>1{print $1,$2,$3}' "$a/regional-sites.csv" >targets
test "$(wc -l < donors)" -eq 312
if [[ ! -f zones.json ]];then
    lat=$(cut -d' ' -f2 targets|paste -sd, -)
    lon=$(cut -d' ' -f3 targets|paste -sd, -)
    curl -fsS --retry 2 "https://archive-api.open-meteo.com/v1/archive?latitude=$lat&longitude=$lon&start_date=2020-01-15&end_date=2020-01-15&timezone=auto&hourly=temperature_2m&models=era5" -o zones.json
fi
jq -er 'to_entries[]|select((.value.location_id//0)==.key)|[.value.timezone,.value.utc_offset_seconds/3600]|@tsv' zones.json > zone-list
test "$(wc -l <zone-list)" -eq 50
echo 'station,zone,offset_hours' > offsets.csv
paste targets zone-list |while read -r id lat lon zone hours; do
    [[ "$zone" =~ ^(America|Pacific)/[A-Za-z_]+$ ]]
    for jan in 1547510400 1579046400 1610668800;do
        [[ "$(TZ=$zone date -r "$jan" +%z)" = "$(printf '%+03d00' "$hours")" ]]
    done
    echo "$id,$zone,$hours" >> offsets.csv
done
if [[ ! -s dem/topography ]];then
    "$r/temperature-terrain.sh" "$a/regional-sites.csv" edges.csv "$h/ned1/2024/ned1-2024.vrt" dem
fi
{ echo 'station,valid,east_grade,north_grade,position_m'; cat dem/topography; } > terrain.csv
for file in offsets edges terrain; do
    cmp "$file.csv" "$a/temperature-$file.csv"
done
for product in prism era;do
    cd "$t/$product"
    if [[ ! -e "$product.parquet" ]]; then
        if [[ $product == prism ]];then
            awk -F, 'NR>1&&$5!="AK"&&$5!="HI"{print $1,$2,$3}' "$a/regional-sites.csv" >sites.txt
            "$r/temperature-prism.sh"
        else
            split -l 24 ../donors group-
            "$r/temperature-era.sh"
        fi
        "$r/pack-temperature.sh" "$product"
    fi
    test -f "$product.json"
    for ext in parquet json;do
        file="$product.$ext"
        if [[ -f "$dest/$file" ]];then cmp "$file" "$dest/$file";else cp "$file" "$dest/$file";fi
    done
done
cd "$dest"
shasum -a256 -c "$a/temperature-cache.sha256"
