#!/bin/bash
# Independent DuckDB readback. Stream legacy layouts through SHA-256 without saving CSV.
set -euo pipefail
[[ $# == 1 || ( $# == 2 && $2 == --retire-fixture-csv ) ]] || exit 2
r=research/ghcn-rs
inputs="$(realpath "$1")/inputs"
bin=${CARGO_TARGET_DIR:-target/ghcn-rs}/release/ghcn-weather
for product in era5 era5-donors prism; do
    "$bin" verify "$inputs" "$product"
done
root="$inputs/weather-v1"
retire=${2:-}
check_projection() {
    local expected=$1 query=$2 file actual
    shift 2
    actual=$(cd "$root" && duckdb -no-agent -batch -bail -csv :memory: "$query" | shasum -a 256 | cut -d' ' -f1)
    [[ $actual == "$expected" ]] || { echo "Unexpected projection $actual" >&2; exit 1; }
    echo "Verified $expected"
    for file in "$@"; do
        if [[ -e "$inputs/$file" ]]; then
            [[ ! -L "$inputs/${file%/*}" && ! -L "$inputs/$file" && -f "$inputs/$file" ]]
            [[ $(shasum -a 256 "$inputs/$file" | cut -d' ' -f1) == "$expected" ]] || exit 1
            if [[ $retire == --retire-fixture-csv ]]; then unlink "$inputs/$file"; fi
        fi
    done
}
check_projection ef85a119ddc674d05dee0acb3783670a86cccdaf7780fd581313260e3adfe17a \
    "SELECT station,utc_hour AS t,temperature_2m_c AS temp,precipitation_mm AS rain FROM read_parquet('era5/*.parquet') ORDER BY station,utc_hour"
check_projection cc8b20120fe1938a271fd18316a8f27e00ed97c16db73a071be74e75c81db0df \
    "SELECT station AS id,utc_hour AS t,precipitation_mm AS rain FROM read_parquet('era5/*.parquet') ORDER BY station,utc_hour" annual/era.csv
check_projection f3ada1e86eb7230a4247a113265d54fae90b912cc9aca05cee01ba405e324825 \
    "SELECT station,prism_date AS label,precipitation_mm AS mm FROM read_parquet('prism/*.parquet') ORDER BY station,prism_date" prism/normalized.csv
check_projection a0c79d890b9bb89f027b60407b67d2ab546632310df369e739e94b366c62ee96 \
    "SELECT station,utc_hour AS t,temperature_2m_c AS temp_c FROM read_parquet('era5-donors/*.parquet') ORDER BY station,utc_hour" donors.csv
check_projection 11f4415e163aa1421818c82dfd6eb90fd50fa094c9fb3ba9a12098c3d2110cc2 \
    "SELECT utc_hour AS t,temperature_2m_c AS temp_c,precipitation_mm AS rain_mm FROM read_parquet('era5/USW00004136.parquet') ORDER BY utc_hour" era5.csv
