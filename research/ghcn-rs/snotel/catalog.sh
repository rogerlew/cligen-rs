#!/bin/bash
# Request all SNTL station elements. AWDB defaults to active sensors only.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
export LC_ALL=C
export api=https://wcc.sc.egov.usda.gov/awdbRestApi/services/v1
mkdir -p "$1/catalog/full"
cd "$1"
get_catalog(){
 local file=$1 resource=$2
 [[ ! -s $file ]] || return 0
 curl -fsSL --compressed --retry 4 --max-time 120 "$api/$resource" -o "$file.tmp"
 jq -e 'length>0' "$file.tmp" >/dev/null
 mv "$file.tmp" "$file"
}
export -f get_catalog
get_catalog catalog/all.json 'stations?stationTriplets=*:*:SNTL&activeOnly=false'
get_catalog catalog/ref.json reference-data
jq -r '.[].stationTriplet' catalog/all.json|sort|xargs -n10 |tr ' ' ',' >catalog/list
xargs -P4 -n1 bash -ec '
 k=${0%%,*}
 get_catalog "catalog/full/${k//:/_}.json" "stations?stationTriplets=$0&activeOnly=false&returnStationElements=true"
' <catalog/list
duckdb -list < "$src/queue.sql"
cmp inventory.csv "$src/../../../docs/work-packages/20261229-snotel/artifacts/inventory.csv"
shasum -a256 catalog/all.json catalog/ref.json catalog/full/*.json queue >catalog.sha256
shasum -a256 -c "$src/../../../docs/work-packages/20261229-snotel/artifacts/queue.sha256"
