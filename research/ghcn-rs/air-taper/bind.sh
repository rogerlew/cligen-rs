#!/bin/bash
# Generate the previous protocol in a fresh directory. Bind only this
# trial's calendar, treatment and scoring, preserving historical hashes.
set -euo pipefail
h=research/ghcn-rs/air-taper
out=$1
research/ghcn-rs/prism-outages/bind.sh "$out"
for f in "$out"/*; do
    sed -i '' -f "$h/calendar.sed" "$f"
done
sed -i '' -f "$h/exposure.sed" "$out"/{selection,roster}.sql
sed -i '' 's/V14 V13 V15/V14 V13 V15 V16 V17/g;s/\[\[ $k == V15 \]\]/[[ $k == V1[567] ]]/' "$out/predict.zsh"
sed -i '' 's/"V14" | "V15"/"V14" | "V15" | "V16" | "V17"/;s/OUTPUT V13|V14|V15/OUTPUT V13|V14|V15|V16|V17/' "$out/bind-humidity.sed"
cat "$h/extend.sh" >> "$out/patch.sh"
cp "$h"/{taper.rs,blind.sql,score.sql} "$out/"
cp "$h/air_keys.rs" "$out/"
sed -i '' '/^cd "\$3"/a\
rustc --edition 2024 -O "$r/air_keys.rs" -o air_keys\
./air_keys "$run/10-1" "$a/sites.csv" > air.ndjson
' "$out/blind.sh"
sed -i '' '/^cmp routes.csv/a\
cmp taper.csv "$a/taper.csv"\
rm air.ndjson
' "$out/score.sh"
