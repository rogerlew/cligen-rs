#!/bin/sh
# Serial PRISM Explorer bulk requests. Archive provider rows as Parquet.
set -eu
p=docs/work-packages/20261228-ghcnh-imputation
cache="$p/raw/prism-window"
archive="$PWD/research/ghcn-rs/prism-source.sh"
mkdir -p "$cache"
(cd "$p/artifacts" && shasum -a 256 -c <<'HASH'
fdd674ce9024708f4d77fb599e0fcc44a203c7d079e71f6697bdd3391072c192  regional-sites.csv
HASH
)
awk -F, 'NR>1 && $5!="AK" && $5!="HI"{print $1,$2,$3}' "$p/artifacts/regional-sites.csv" > "$cache/sites.txt"
cd "$cache"
test "$(wc -l < sites.txt)" -eq 41
column() { cut -d ' ' -f"$1" sites.txt | paste -sd '|' -; }
root=https://prism.oregonstate.edu/explorer
rpc="$root/dataexplorer/rpc.php"
for year in 2019 2020 2021 2022; do
    if test -e "$year.parquet" || test -e "$year.json"; then
        "$archive" verify "$year"
        continue
    fi
    if test -f "$year.csv"; then
        "$archive" pack "$year"
        continue
    fi
    from="${year}0101"
    to="${year}1231"
    if test "$year" = 2022; then to=20220101; fi
    curl -fsS --max-time 60 -d "proc=gridserv&call=pp/daily_timeseries_mp&range=daily&spares=800m&start=$from&end=$to&units=si&stats=ppt&interp=0" \
        --data-urlencode "names=$(column 1)" --data-urlencode "lats=$(column 2)" --data-urlencode "lons=$(column 3)" \
        "$rpc" -o "$year.submit"
    token=$(jq -er 'select(.errors==false) | .gricket | select(test("^[a-zA-Z0-9]+$"))' "$year.submit")
    attempt=0
    while test "$attempt" -lt 60; do
        sleep 5
        curl -fsS --retry 2 --max-time 60 -d "proc=gridserv&call=pp/checkup&gricket=$token" "$rpc" -o "$year.status"
        jq -e '.errors==false' "$year.status" >/dev/null
        if file=$(jq -er '.result.csv // empty' "$year.status"); then break; fi
        attempt=$((attempt+1))
    done
    test "$attempt" -lt 60
    test "$file" = "$token/PRISM_ppt_stable_800m_${from}_$to.csv"
    curl -fsS --retry 2 --max-time 120 "$root/tmp/$file" -D "$year.headers" -o "$year.part"
    test "$(wc -c < "$year.part")" -eq "$(jq -er '.result.csvsize' "$year.status")"
    "$archive" pack "$year"
done
