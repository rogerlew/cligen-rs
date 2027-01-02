#!/bin/bash
set -eu
column() { cut -d ' ' -f"$1" sites.txt | paste -sd '|' -; }
root=https://prism.oregonstate.edu/explorer
rpc="$root/dataexplorer/rpc.php"
for stat in tmin tmax;do
for year in 2022 2023 2024 2025;do
 base=$stat-$year
 [[ -f $base.part ]] && continue
 from="${year}0101"; to="${year}1231"
 if [[ $year = 2022 ]]; then from=20220102; fi
 if [[ $year = 2025 ]]; then to=20250102; fi
 curl -fsS --retry 2 --max-time 60 -d "proc=gridserv&call=pp/daily_timeseries_mp&range=daily&spares=800m&start=$from&end=$to&units=si&stats=$stat&interp=0" \
        --data-urlencode "names=$(column 1)" --data-urlencode "lats=$(column 2)" --data-urlencode "lons=$(column 3)" "$rpc" -o "$base.submit"
 token=$(jq -er 'select(.errors==false) | .gricket | select(test("^[a-zA-Z0-9]+$"))' "$base.submit")
 for i in {1..60};do
  sleep 5
  curl -fsS --retry 2 --max-time 60 -d "proc=gridserv&call=pp/checkup&gricket=$token" "$rpc" -o "$base.status"
  jq -e '.errors==false' "$base.status" >/dev/null
  if file=$(jq -er '.result.csv // empty' "$base.status");then break;fi
 done
 test "$file" = "$token/PRISM_${stat}_stable_800m_${from}_$to.csv"
 curl -fsS --retry 2 --max-time 120 "$root/tmp/$file" -o "$base.tmp"
 test "$(wc -c < "$base.tmp")" -eq "$(jq -er '.result.csvsize' "$base.status")"
 mv "$base.tmp" "$base.part"
 echo "$base acquired"
done
done
