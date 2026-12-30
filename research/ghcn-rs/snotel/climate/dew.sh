#!/bin/bash
set -euo pipefail
export LC_ALL=C
sn=$(cd "$(dirname "$0")/.." && pwd)
mkdir -p dew
cp dew-sites.csv dew/sites.csv
cd dew
tail -n +2 sites.csv | split -l 47 - batch-
sed 's/tmin tmax tdmean ppt/tdmean/' "$sn/../station-reconstruction/prism.sh" > receive.sh
for f in batch-??;do
 mkdir -p "$f.stage/prism"
 { head -1 sites.csv;cat "$f"; } > "$f.stage/sites.csv"
 bash receive.sh "$f.stage/prism"
done
bash -c "$(sed 's/-eq 11/-eq 14/;s/2022-01-01/2025-12-31/g;s/9498/10958/g;s/508/622/g' "$sn/humidity-pack.sh")" "$sn/humidity-pack.sh"
