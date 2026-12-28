#!/bin/bash
set -euo pipefail
r=$PWD/research/ghcn-rs/humidity-validation
cd "$1"
for file in prism/*.part;do
   grep -q 'Dataset: AN91d' "$file"
   grep -q 'Grid Cell Interpolation: Off' "$file"
   grep -q 'ending at 1200 UTC' "$file"
done
cmp locations transport/temperature_2m/points
cmp locations transport/dew_point_2m/points
cmp targets transport/precipitation/points
shasum -a 256 prism/*.part transport/*/{points,year_*.bin} > transport.sha256
rustc --edition 2024 -O "$r/bulk.rs" -o transport/normalize
(cd transport; ./normalize > series.ndjson)
duckdb -no-agent -batch -bail -csv :memory: < "$r/pack.sql"
(
 cd base
 for f in channels stations hourly era daily prism;do
   axis='Gregorian UTC [2015-01-01 08Z,2018-01-01 08Z), 26304 hourly starts'
   case "$f" in
     channels|stations) source="NOAA GHCNh masked, air and dew point C, RH percent";;
     hourly|era) source="Open-Meteo ERA5 nearest, air and dew point C at start, precipitation mm ending one hour later";;
     daily|prism) source="PRISM AN91d 800m, temperature and mean dew point C";axis="1097 days ending 12Z, labels 2015-01-01 through 2018-01-01";;
   esac
   sha=$(shasum -a256 "$f.parquet"|cut -d' ' -f1)
   jq -n --arg sha "$sha" --arg src "$source" --arg axis "$axis" '{schema:"humidity-holdout-v1",source:$src,axis:$axis,parquet_sha256:$sha}' > "$f.json"
 done
 shasum -a 256 *.parquet *.json > ../cache.sha256
)
