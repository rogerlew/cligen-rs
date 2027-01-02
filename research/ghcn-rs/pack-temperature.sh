#!/bin/bash
# Normalize and check original units, times, coordinates and coverage before discarding transport files.
set -eu
r=$(cd "$(dirname "$0")" && pwd)
case "$1" in
    era)
        echo 'batch,k,station,lat,lon' > positions
        awk '{print FILENAME","FNR-1","$1","$2","$3}' group-?? >> positions
        source="Open-Meteo ERA5, nearest cell, elevation=nan"
        axis="UTC hourly instant, 2019-01-01 08:00 to 2022-01-01 07:00 inclusive"
        files=(group-??.json)
        ;;
    prism)
        source="PRISM Climate Group, Oregon State University, AN91d 800 m"
        axis="Daily interval ending at 12:00 UTC on label 2019-01-01 to 2022-01-01 inclusive"
        files=(tmin-*.part tmax-*.part)
        for file in "${files[@]}";do
            grep -q 'Dataset: AN91d' "$file" && grep -q 'Grid Cell Interpolation: Off' "$file" && grep -q 'ending at 1200 UTC' "$file" || exit 1
        done
        ;;
    *) exit 2;;
esac
duckdb -no-agent -batch -bail :memory: <"$r/sql/temperature-$1.sql"
sha=$(shasum -a256 "$1.parquet"|cut -d' ' -f1)
jq -n --arg s "$source" --arg a "$axis" --arg sha "$sha" '{schema:"temperature-v1",source:$s,axis:$a,units:"C",parquet_sha256:$sha}' >"$1.json"
shasum -a256 "${files[@]}" >transport.sha256
for file in "${files[@]}"; do unlink "$file"; done
