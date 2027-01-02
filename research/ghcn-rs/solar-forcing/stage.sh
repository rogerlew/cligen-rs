#!/bin/bash
set -euo pipefail
d=$PWD/docs/work-packages
r=$PWD/research/ghcn-rs
v=$r/solar-forcing
a=$d/20261228-solar-forcing/artifacts
hist=$d/20261228-solar-validation
wx=$d/20261228-thermo-comparison
work=$1
(cd "$hist/raw/fixture";shasum -a256 -c "$hist/artifacts/inputs.sha256" >/dev/null)
(cd "$wx/raw/bulk";grep '  weather\.' "$wx/artifacts/fixture.sha256"|shasum -a256 -c - >/dev/null)
cd "$work"
test ! -e archive.duckdb
# Confirm that other measurements span the requested interval at uninstrumented sites.
while read -r id name lat lon;do
  if grep -q "^$id,.*unmeasured$" inventory.csv;then
    awk '$9 > -9000 {if ($2$3<="201901010900")a=1;if ($2$3>="202201010800")b=1} END{exit !(a&&b)}' noaa/CRNH0203-20{19,22}-"$name".txt
  fi
done < "$v/stations"
sed -e "s|@R@|$r|g;s|@HIST@|$hist/raw/fixture/inputs|g;s|@WX@|$wx/raw/bulk|g" "$v/archive.sql" |
 duckdb -no-agent -batch -bail -csv archive.duckdb
for fold in 0 1 2 3 4 confirm apply;do
  mkdir -p "folds/$fold/inputs"
  sed "s/@F@/$fold/g" "$v/partition.sql" | duckdb -no-agent -readonly -batch -bail -csv archive.duckdb
done
shasum -a256 folds/*/inputs/*.parquet > inputs.sha256
