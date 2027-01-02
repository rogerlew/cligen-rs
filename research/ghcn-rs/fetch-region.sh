#!/bin/sh
# Transport only. The projected values are independently pinned before inference.
set -eu
p=docs/work-packages/20261228-ghcnh-imputation
dir="$p/raw/regions/era"
mkdir -p "$dir"
test "$(shasum -a 256 "$p/artifacts/regional-sites.csv" | cut -d' ' -f1)" = fdd674ce9024708f4d77fb599e0fcc44a203c7d079e71f6697bdd3391072c192
tail -n +2 "$p/artifacts/regional-sites.csv" | cut -d, -f1-3 | xargs -P 3 -n 1 sh -ec '
    dir=$1
    IFS=,
    set -- $2
    file="$dir/$1.json"
    url="https://archive-api.open-meteo.com/v1/archive?latitude=$2&longitude=$3&models=era5&elevation=nan&cell_selection=nearest&start_date=2019-01-01&end_date=2022-01-01&hourly=temperature_2m,precipitation&timezone=GMT"
    if test ! -s "$file"; then
        curl --silent --show-error --fail --retry 2 --max-time 90 "$url" -o "$file.part"
        printf "%s\n" "$url" > "$file.url"
        mv "$file.part" "$file"
    fi
' fetch "$dir"
