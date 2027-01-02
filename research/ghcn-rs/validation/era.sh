#!/bin/bash
set -eu
for group in group-??;do
 [ -s "$group.json" ] && continue
 lat=$(cut -d' ' -f2 "$group"|paste -sd, -)
 lon=$(cut -d' ' -f3 "$group"|paste -sd, -)
 elev=$(awk '{print "nan"}' "$group"|paste -sd, -)
 url="https://archive-api.open-meteo.com/v1/archive?latitude=$lat&longitude=$lon&models=era5&elevation=$elev&cell_selection=nearest&start_date=2022-01-02&end_date=2025-01-02&hourly=temperature_2m&timezone=GMT"
 curl -sS --retry 2 --max-time 120 "$url" -o "$group.tmp"
 if ! jq -e 'type=="array"' "$group.tmp" >/dev/null;then head -c 180 "$group.tmp"; exit 1;fi
 mv "$group.tmp" "$group.json"; echo "$group ok"
done
