#!/bin/bash
set -euo pipefail
r=$PWD/research/ghcn-rs/validation
h=$PWD/docs/work-packages/20261226-ghcn/raw/hourly
out=$1
(cd "$h/national" && sed "s|@OUT@|$out|g" "$r/candidates.sql" |duckdb -no-agent -batch -bail :memory:)
cd "$out"
awk 'BEGIN{CONVFMT="%.10g";OFMT="%.10g";print "station|lat|lon|z|state|name"}/^US/{print substr($0,1,11)"|"substr($0,13,8)+0"|"substr($0,22,9)+0"|"substr($0,32,6)+0"|"substr($0,39,2)"|"substr($0,42,30)}' "$h/ghcnh-station-list.txt" > meta
duckdb -no-agent -batch -bail :memory: < "$r/selection.sql"
awk -f "$r/edges.awk" options > edges.csv
awk -F, 'FNR==1{next} NR==FNR{print $1,$2,$3;next}{print $2,$4,$5}' sites.csv edges.csv | LC_ALL=C sort -u > locations
awk -F, 'NR>1 && $5!="AK" && $5!="HI"{print $1,$2,$3}' sites.csv > continental
