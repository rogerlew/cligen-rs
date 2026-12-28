#!/bin/bash
set -euo pipefail
p=$PWD/docs/work-packages/20261228-ghcnh-imputation/artifacts
s=$1
pred=$2
(cd "$pred"; grep -E '  T1[34]/' "$p/temperature-hybrid-forecasts.sha256" |shasum -a 256 -c -)
cd "$s"
echo probe >fixture/private/manifest.csv
echo probe >conditional/private/manifest.csv
mkdir -p fixture/inputs/air
while IFS=, read -r id lat lon z state;do
    [[ "$id" == station ]] && continue
    method=T14
    if [[ "$state" == AK || "$state" == HI ]];then method=T13;fi
    grep "^$id," "$pred/$method/frozen.csv" |cut -d, -f2 |grep -qx "$(shasum -a 256 "$pred/$method/$id" |cut -d' ' -f1)"
    cp "$pred/$method/$id" fixture/inputs/air/
done < sites.csv
for file in fixture/inputs/{channels,era,prism}.parquet fixture/private/truth.parquet conditional/inputs/temperature.parquet; do
  case "$file" in
    *channels*) origin="GHCNh development masked arrays, T and Td degC, RH percent, rain mm";;
    *era*) origin="Open-Meteo ERA5 nearest cells T and Td degC, target precipitation mm per hour";;
    *prism*) origin="PRISM AN91d tdmean degC, 1097 dates ending 12Z, 2019-01-01 to 2022-01-01";;
    *truth*) origin="GHCNh development hidden keys and labels, T and Td degC, RH percent, rain mm";;
    *temperature*) origin="Conditional experiment only, GHCNh development temperature degC";;
  esac
  jq -n --arg source "$origin" --arg digest "$(shasum -a 256 "$file" |cut -d' ' -f1)" '{schema:"humidity-v1",source:$source,start_utc:"2019-01-01T08:00Z",hours:26304,parquet_sha256:$digest}' > "${file%.parquet}.json"
done
cp -R fixture/inputs/. conditional/inputs/
(cd fixture/inputs && shasum -a 256 *.parquet *.json air/*) > input.sha256
(cd conditional/inputs && shasum -a 256 temperature.*) >> input.sha256
(cd fixture/private && shasum -a 256 truth.*) > truth.sha256
