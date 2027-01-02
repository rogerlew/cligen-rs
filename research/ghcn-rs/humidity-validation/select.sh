#!/bin/bash
set -euo pipefail
r=$PWD/research/ghcn-rs
h=$PWD/docs/work-packages/20261226-ghcn/raw/hourly
p=$PWD/docs/work-packages
cd "$1"
awk 'BEGIN{CONVFMT="%.10g";OFMT="%.10g";print "station|lat|lon|z|state|name"}/^US/{print substr($0,1,11)"|"substr($0,13,8)+0"|"substr($0,22,9)+0"|"substr($0,32,6)+0"|"substr($0,39,2)"|"substr($0,42,30)}' "$h/ghcnh-station-list.txt" > meta
sed "s|@MASK@|$h/national/mask-1397b0e217b4e086|g;s|@P@|$p|g" "$r/humidity-validation/selection.sql" | duckdb -no-agent -batch -bail :memory:
awk -f "$r/validation/edges.awk" options > edges.csv
awk -F, 'FNR==1{next} NR==FNR{print $1,$2,$3;next}{print $2,$4,$5}' sites.csv edges.csv | LC_ALL=C sort -u > locations
awk -F, 'NR>1{print $1,$2,$3}' sites.csv > targets
mkdir -p prism
awk -F, 'NR>1 && $5!="AK" && $5!="HI"{print $1,$2,$3}' sites.csv > prism/sites.txt
