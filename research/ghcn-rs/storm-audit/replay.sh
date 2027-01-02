#!/bin/bash
# Read-only check of 13 hours against original GHCNh, ISD and ASOS reports.
set -euo pipefail
export LC_ALL=C
src=$(cd "$(dirname "$0")" && pwd)
pk=$(cd "$src/../../../docs/work-packages" && pwd)
h=$pk/20261226-ghcn/raw/hourly
export PATH=$h/national/bin:$PATH
wp=$pk/20261230-ghcn-storm-audit
archive=$pk/20261230-ghcn-climate
mkdir -p "$wp"/{raw,artifacts}
cd "$wp/raw"
ln -sfn "$h/parquet" original
ln -sfn "$archive/raw/output/climate.duckdb" climate.duckdb
ln -sfn "$archive/artifacts/estimated-extremes.csv" flagged.csv
ln -sfn "$src/sites.txt" sites.txt
fetch() {
 if [[ ! -s $1 ]];then
  curl -fsSL --retry 2 --max-time 90 "$2" -o "$1.part"
  mv "$1.part" "$1"
 fi
 echo "$1,$2" >> urls
}
base=https://www.ncei.noaa.gov/pub/data
echo filename,url > urls
while read -r id usaf wban dt;do
 y=${dt:0:4}
 fetch "$id.gz" "$base/noaa/$y/$usaf-$wban-$y.gz"
 case $id in
  MKE|PBI|ATT|PNS|ILM|LBT|HBG) fetch "$id.dat" "$base/asos-onemin/6406-$y/64060K$id${dt:0:6}.dat";;
  MKK) fetch HMK.gz "$base/noaa/2004/911860-99999-2004.gz";;
 esac
 echo "original/$y/GHCNh_USW000${wban}_$y.parquet,local" >>urls
done < sites.txt
if [[ -e ../artifacts/inputs.sha256 ]];then
 shasum -a256 -c --quiet ../artifacts/inputs.sha256
else
 tail -n +2 urls|cut -d, -f1|xargs shasum -a256 > ../artifacts/inputs.sha256
fi
cp urls ../artifacts/sources.csv
# Retain whole records with their type and remarks. Filter within SQL on UTC.
while read -r id usaf wban dt;do
 next=$(date -j -u -v+1d -f %Y%m%d "$dt" +%Y%m%d)
 gzip -dc "$id.gz" |awk -v day="$dt" -v nxt="$next" -v id="$id" 'substr($0,16,8)==day||substr($0,16,8)==nxt{print id "\t" $0}'
done < sites.txt > isd.tsv
gzip -dc HMK.gz |awk 'substr($0,16,8)~/^2004010[34]$/{print "MKK\t" $0}' >> isd.tsv
duckdb -readonly -list climate.duckdb < "$src/audit.sql"
