#!/bin/sh
# Transport only. Never replace a cached response.
set -eu
p=docs/work-packages/20261228-ghcnh-imputation
cache="$p/raw/rain-window/era"
mkdir -p "$cache"
while read -r id url; do
    case "$id" in US[A-Z0-9][A-Z0-9][A-Z0-9][A-Z0-9][A-Z0-9][A-Z0-9][A-Z0-9][A-Z0-9][A-Z0-9]) ;; *) exit 2;; esac
    case "$url" in https://archive-api.open-meteo.com/v1/archive\?*) ;; *) exit 2;; esac
    file="$cache/$id.json"
    if ! test -f "$file"; then
        curl --fail --silent --show-error --max-time 60 --retry 2 "$url" -o "$file.part"
        mv "$file.part" "$file"
        echo "$id"
    fi
done < "$p/artifacts/window-requests.txt"
