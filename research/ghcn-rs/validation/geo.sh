#!/bin/bash
set -euo pipefail
r=$PWD/research/ghcn-rs
vrt=$PWD/docs/work-packages/20261226-ghcn/raw/ned1/2024/ned1-2024.vrt
cd "$1"
awk -F, 'NR>1{print $1,$2,$3}' sites.csv > targets
if [[ ! -s zones ]];then
 lat=$(cut -d' ' -f2 targets|paste -sd, -)
 lon=$(cut -d' ' -f3 targets|paste -sd, -)
 curl -fsS --retry 2 "https://archive-api.open-meteo.com/v1/archive?latitude=$lat&longitude=$lon&start_date=2023-01-15&end_date=2023-01-15&timezone=auto&hourly=temperature_2m&models=era5" -o zones.tmp
 jq -er 'to_entries[]|select((.value.location_id//0)==.key)|[.value.timezone,.value.utc_offset_seconds/3600]|@tsv' zones.tmp >zone-list
 test "$(wc -l <zone-list)" -eq 64
 mv zone-list zones
 rm zones.tmp
fi
echo 'station,zone,offset_hours' > offsets.csv
paste targets zones |while read -r id lat lon zone hours; do
    [[ "$zone" =~ ^(America|Pacific)/[A-Za-z_/]+$ ]]
    for jan in 1642204800 1673740800 1705276800 1736899200;do
        [[ "$(TZ=$zone date -r "$jan" +%z)" = "$(printf '%+03d00' "$hours")" ]]
    done
    echo "$id,$zone,$hours" >> offsets.csv
done
test "$(wc -l <offsets.csv)" -eq 65
"$r/temperature-terrain.sh" sites.csv edges.csv "$vrt" dem
{ echo 'station,valid,east_grade,north_grade,position_m'; cat dem/topography; } > terrain.csv
