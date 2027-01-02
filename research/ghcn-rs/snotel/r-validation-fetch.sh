#!/bin/bash
# Extend only the moisture cells needed for the joint validation.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
export LC_ALL=C
case "$1" in
 era)
 mkdir -p era
 cp dew-cells era/cells
 cp dew-extra era/extra
 cp "$src/../station-reconstruction/receive.mjs" era/
 cd era
 if [[ ! -d node_modules/@openmeteo/file-reader ]];then
   npm install --ignore-scripts --no-audit --no-fund --save-exact @openmeteo/file-reader@0.0.21
 fi
 {
   printf 'year_%s extra\n' {1996..2021}
   printf 'chunk_%s cells\n' {904..974}
 } | xargs -P 4 -n2 bash -ec '
 for pause in 1 5 15;do
   node --max-old-space-size=160 receive.mjs dew_point_2m "$0" "$1" && exit 0
   sleep "$pause"
 done
 exit 1'
 ;;
 prism)
 mkdir -p prism
 cp dew-sites.csv prism/sites.csv
 cd prism
 tail -n +2 sites.csv | split -l 47 - batch-
 sed 's/tmin tmax tdmean ppt/tdmean/' "$src/../station-reconstruction/prism.sh" > receive.sh
 for f in batch-??;do
   mkdir -p "$f.stage/prism"
   { head -1 sites.csv;cat "$f"; } > "$f.stage/sites.csv"
   bash receive.sh "$f.stage/prism"
 done
 bash -c "$(sed 's/-eq 11/-eq 2/;s/2022-01-01/2025-12-31/g;s/9498/10958/g;s/508/70/g' "$src/humidity-pack.sh")" "$src/humidity-pack.sh"
 ;;
 *) exit 2;;
esac
