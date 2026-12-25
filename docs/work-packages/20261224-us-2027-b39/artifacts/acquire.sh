#!/usr/bin/env bash
# Retain public metadata privately. No grid extraction or gauge time series.
set -euo pipefail
umask 077
mkdir -p "$1"
cd "$1"
fetch_metadata() {
    if [[ ! -s "$2" ]]; then
        curl -fsSL --max-time 120 "$1" -o "$2.part"
        mv "$2.part" "$2"
        sleep 1
    fi
}
service=https://services.nacse.org/prism/data/get
releases="$service/releaseDate/us/800m/ppt/19910101/20201231?json=true"
fetch_metadata "$releases" before.json
for year in {1991..2020}; do
    printf -v day '%04d%02d15' "$year" "$(((year-1991)%12+1))"
    fetch_metadata "$service/us/800m/ppt/$day" "$day.zip"
done
fetch_metadata "$releases" after.json
cmp before.json after.json
ars=https://www.ars.usda.gov/plains-area/temple-tx/grassland-soil-and-water-research-laboratory/docs
fetch_metadata "https://www.ebi.ac.uk/europepmc/webservices/rest/PMC13494067/fullTextXML" paper.xml
fetch_metadata "$ars/riesel-rainfall-subdaily-data/" 10216.html
for gauge in 69 70 70a 69b 84a 75a 89 w1b w2 w2a w3 w4 w5a w6 w9; do
    fetch_metadata "$ars/rainfall-records-for-raingauge-$gauge/" "$gauge.html"
done
archive=https://data.prism.oregonstate.edu/archive/normals/us/1981-2010/800m/ppt/monthly
for month in {01..12}; do
    fetch_metadata "$archive/PRISM_ppt_30yr_normal_1981_2010_800m_${month}_bil.zip" "norm$month.zip"
done
