#!/bin/bash
# From repository root. Use a new absolute work directory.
set -euo pipefail
[[ $# == 3 && $1 = /* && $2 = /* && $3 = /* ]] || { echo "stage.sh NEW_ROOT TEMPERATURE_FIXTURE T13_T14_DIRECTORY" >&2;exit 2; }
r=$PWD/research/ghcn-rs/humidity
a=$PWD/docs/work-packages/20261228-humidity/artifacts
d=$PWD/docs/work-packages/20261228-ghcnh-imputation/artifacts
mask=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/mask-1397b0e217b4e086
out=$1
fx=$2
mkdir -p "$out"/{conditional,fixture}/{inputs,private} "$out"/{transport,prism}
sql(){
    sed "s|@A@|$d|g;s|@MASK@|$mask|g;s|@FX@|$fx|g" "$r/$1.sql" |duckdb -no-agent -batch -bail :memory:
}
(
cd "$out"
sql preflight
sql keys
for name in sites edges support visible cases;do cmp "$name.csv" "$a/$name.csv";done
awk -F, 'NR>1 && $5!="AK" && $5!="HI"{print $1,$2,$3}' sites.csv > prism/sites.txt
awk -F, 'FNR==1{next}NR==FNR{print $1,$2,$3;next}{print $2,$4,$5}' sites.csv edges.csv |LC_ALL=C sort -u > transport/points
(cd prism; "$r/prism.sh"
 for f in tdmean-*.part;do
   grep -q 'Dataset: AN91d' "$f"
   grep -q 'Grid Cell Interpolation: Off' "$f"
   grep -q 'ending at 1200 UTC' "$f"
 done)
(cd transport
 if [[ -s year_2019.bin ]];then
   (cd ..;grep '  transport/' "$a/transport.sha256"|shasum -a 256 -c -)
   rustc --edition 2024 -O "$r/bulk.rs" -o normalize
   ./normalize > dew.ndjson
 else
   "$r/era.sh"
 fi
)
sql pack
)
"$r/seal.sh" "$out" "$3"
cmp "$out/input.sha256" "$a/input.sha256"
cmp "$out/truth.sha256" "$a/truth.sha256"
# Only remove the temporary weather responses after the normalized digests pass.
(cd "$out";rm prism/tdmean-*.part transport/dew.ndjson
if [[ -f transport/group-aa.json ]];then rm transport/group-??.json;fi)
