#!/bin/bash
set -euo pipefail
cd "$1"
awk -F, 'NR>1&&$5!="AK"&&$5!="HI"{print $1,$2,$3}' ../sites.csv >sites.txt
column() { cut -d ' ' -f"$1" sites.txt | paste -sd '|' -; }
root=https://prism.oregonstate.edu/explorer
rpc="$root/dataexplorer/rpc.php"
for stat in tmin tmax tdmean ppt; do
 [[ -s $stat.part || -s $stat.parquet ]] && continue
 test -s "$stat.submit" || curl -fsS --retry 2 --max-time 90 -d "proc=gridserv&call=pp/daily_timeseries_mp&range=daily&spares=800m&start=19960101&end=20251231&units=si&stats=$stat&interp=0" \
 --data-urlencode "names=$(column 1)" --data-urlencode "lats=$(column 2)" --data-urlencode "lons=$(column 3)" "$rpc" -o "$stat.submit"
 token=$(jq -er 'select(.errors==false) | .gricket | select(test("^[a-zA-Z0-9]+$"))' "$stat.submit")
 for i in {1..90};do
  curl -fsS --retry 2 --max-time 60 -d "proc=gridserv&call=pp/checkup&gricket=$token" "$rpc" -o "$stat.status"
  if file=$(jq -er '.result.csv // empty' "$stat.status");then break;fi
  sleep 5
 done
 test "$file" = "$token/PRISM_${stat}_stable_800m_19960101_20251231.csv"
 curl -fsS --retry 2 --max-time 120 "$root/tmp/$file" -o "$stat.tmp"
 test "$(wc -c < "$stat.tmp")" -eq "$(jq -er '.result.csvsize' "$stat.status")"
 mv "$stat.tmp" "$stat.part"
 echo "$stat acquired"
done
