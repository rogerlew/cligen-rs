#!/bin/bash
# Build on a miss. A hit is verified offline without reading any HTTP responses.
set -euo pipefail
[[ $# == 1 || $# == 2 ]] || { echo 'usage: stage-weather.sh FIXTURE [era5|era5-donors|prism|all]' >&2; exit 2; }
p="$PWD/docs/work-packages/20261228-ghcnh-imputation"
r="$PWD/research/ghcn-rs"
inputs="$(realpath "$1")/inputs"
test -d "$inputs" && test ! -L "$inputs" || exit 2
bin=${CARGO_TARGET_DIR:-target/ghcn-rs}/release/ghcn-weather
export POLARS_MAX_THREADS=1
stage() {
    local product=$1 dir="$inputs/weather-v1/$1"
    if [[ -e $dir || -L $dir ]]; then
        "$bin" verify "$inputs" "$product"
        echo "Verified $product"
        return
    fi
    case "$product" in
        era5)
            "$r/fetch-region.sh"
            (cd "$p/raw/regions/era"
             { echo "SET VARIABLE sites='../../../artifacts/regional-sites.csv';"; cat "$r/sql/regional-era.sql"; } |
                duckdb -no-agent -batch -bail -csv :memory:) | "$bin" build "$inputs" era5
            ;;
        era5-donors)
            local donors="$p/raw/era-neighbors"
            mkdir -p "$donors"
            while read -r id url; do
                [[ $id =~ ^USW[0-9]{8}$ ]] || continue
                [[ $url == https://archive-api.open-meteo.com/v1/archive\?* ]] || exit 2
                if ! test -f "$donors/$id.json"; then
                    curl -fsS --retry 2 --max-time 60 "$url" -o "$donors/$id.part"
                    printf '%s' "$url" > "$donors/$id.url"
                    mv "$donors/$id.part" "$donors/$id.json"
                fi
            done < "$p/artifacts/era5-requests.txt"
            (cd "$donors"; duckdb -no-agent -batch -bail -csv :memory: < "$r/sql/era5-donors.sql") |
                "$bin" build "$inputs" era5-donors
            ;;
        prism)
            "$r/fetch-prism-window.sh"
            local cache="$p/raw/prism-window"
            for year in 2019 2020 2021 2022; do
                end="$year-12-31"
                if test "$year" = 2022; then end=2022-01-01; fi
                jq -jr '.original_header' "$cache/$year.json" | tr -d '\r' | sed '9,10d' | diff - <(cat <<META
PRISM Time Series Data
Locations: 41
Climate variable: ppt
Spatial resolution: 800m
Period: $year-01-01 - $end
Dataset: AN91d
PRISM day definition: 24 hours ending at 1200 UTC on the day shown
Grid Cell Interpolation: Off
Name,Longitude,Latitude,Elevation (m),Date,ppt (mm)
META
)
            done
            (cd "$cache"; duckdb -no-agent -batch -bail -csv :memory: < "$r/sql/prism-window.sql") |
                "$bin" build "$inputs" prism
            ;;
        *) echo 'unknown weather product' >&2; exit 2;;
    esac
    echo "Built $product"
}
if [[ ${2:-all} == all ]]; then
    stage era5
    stage era5-donors
    stage prism
else
    stage "$2"
fi
