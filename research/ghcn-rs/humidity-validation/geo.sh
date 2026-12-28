#!/bin/bash
set -euo pipefail
r=$PWD/research/ghcn-rs
vrt=$PWD/docs/work-packages/20261226-ghcn/raw/ned1/2024/ned1-2024.vrt
cd "$1"
awk -F, 'NR>1{print $1,$2,$3}' sites.csv > targets
cut -d, -f2,3 "$r/../../docs/work-packages/20261228-humidity-validation/artifacts/offsets.csv" |tail -n +2|tr , " " > zones
echo 'station,zone,offset_hours' > offsets.csv
paste targets zones |while read -r id lat lon zone hours; do
    [[ "$zone" =~ ^(America|Pacific)/[A-Za-z_/]+$ ]]
    for jan in 1421280000 1452816000 1484438400 1515974400;do
        [[ "$(TZ=$zone date -r "$jan" +%z)" = "$(printf '%+03d00' "$hours")" ]]
    done
    echo "$id,$zone,$hours" >> offsets.csv
done
test "$(wc -l <offsets.csv)" -eq 65
"$r/temperature-terrain.sh" sites.csv edges.csv "$vrt" dem
{ echo 'station,valid,east_grade,north_grade,position_m'; cat dem/topography; } > terrain.csv
