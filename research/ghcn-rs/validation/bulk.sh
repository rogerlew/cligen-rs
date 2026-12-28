#!/bin/bash
# Optional local transport when using the public ERA5 chunk files.
set -euo pipefail
r=$PWD/research/ghcn-rs/validation
cd "$1/transport"
{ head -3 ../era/group-aa; cat ../era/group-a{q,r,s}; }|cmp - points
jq -e '.[0:3]|all(.hourly.time[0]=="2022-01-02T00:00" and .hourly.time[-1]=="2025-01-02T23:00" and (.hourly.time|length)==26328)' ../era/group-aa.json >/dev/null
jq -r '.[0:3][]|.hourly.temperature_2m[]' ../era/group-aa.json > overlap
rustc -O --edition 2024 "$r/bulk.rs" -o normalize
./normalize > batch
for g in q r s;do
  case "$g" in q) rows='1,24p';; r) rows='25,48p';; s) rows='49,61p';; esac
  sed -n "$rows" batch|jq -cs --slurpfile api ../era/group-aa.json 'map(.hourly.time=$api[0][0].hourly.time)' > "../era/group-a$g.json"
done
rm batch overlap
