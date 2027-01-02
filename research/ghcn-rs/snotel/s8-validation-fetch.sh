#!/bin/bash
# Extend the S7 thermal caches for the temperature-only transfer panel.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
export LC_ALL=C
case "$1" in
 era)
 mkdir -p era
 cp cells era/cells
 cp cells era/extra
 cp "$src/../station-reconstruction/receive.mjs" era/
 cd era
 if [[ ! -d node_modules/@openmeteo/file-reader ]];then
   npm install --ignore-scripts --no-audit --no-fund --save-exact @openmeteo/file-reader@0.0.21
 fi
 printf '%s\n' year_{1996..2021} chunk_{904..974} | xargs -P 4 -n1 bash -ec '
 for pause in 1 5 15;do
   node --max-old-space-size=160 receive.mjs temperature_2m "$0" cells && exit 0
   sleep "$pause"
 done
 exit 1'
 ;;
 prism)
 mkdir -p extension/batch-aa.stage/prism
 cp new-sites.csv extension/sites.csv
 cd extension
 tail -n +2 sites.csv > batch-aa
 cp sites.csv batch-aa.stage/
 sed 's/tmin tmax tdmean ppt/tmin tmax/' "$src/../station-reconstruction/prism.sh" > receive.sh
 bash receive.sh batch-aa.stage/prism
 # Same verified station packer, with 33 sites in a single batch.
 bash -c "$(sed 's/n=114 days=10958 batches=6/n=33 days=10958 batches=2/' "$src/temperature-pack.sh")" "$src/temperature-pack.sh" station
 ;;
 *) exit 2;;
esac
