#!/bin/bash
set -euo pipefail
r=$PWD/research/ghcn-rs/humidity-validation
a=$PWD/docs/work-packages/20261228-humidity-validation/artifacts
n=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national
s=$1
mkdir -p "$s"/{base,private}
"$r/select.sh" "$s"
(cd "$s"
 sed "s|@N@|$n|g" "$r/preflight.sql" |duckdb -no-agent -batch -bail -csv :memory:
 shasum -a 256 -c "$a/keys.sha256"
)
for f in sites edges pool audit; do cmp "$s/$f.csv" "$a/$f.csv"; done
"$r/geo.sh" "$s"
for f in terrain offsets;do cmp "$s/$f.csv" "$a/$f.csv";done
if [[ -n ${2:-} ]];then
    (cd "$2/base";shasum -a 256 -c "$a/cache.sha256")
    cp "$2/base/"*.json "$s/base/"
    for f in daily hourly era prism stations;do cp "$2/base/$f.parquet" "$s/base/";done
else
    (cd "$s/prism"; "$r/prism.sh")
    "$r/pack.sh" "$s"
fi
(cd "$s/base"; shasum -a 256 -c "$a/cache.sha256")
if [[ -z ${2:-} ]];then rm "$s"/prism/*.part "$s/transport/series.ndjson";fi
