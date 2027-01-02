#!/bin/bash
# Run in the validation staging directory. Reuse the frozen development cache.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
mkdir -p era
cp wind-cells era/cells
cp wind-extra era/extra
cp "$src/../station-reconstruction/receive.mjs" era/
cd era
if [[ ! -d node_modules/@openmeteo/file-reader ]];then
 npm install --ignore-scripts --no-audit --no-fund --save-exact @openmeteo/file-reader@0.0.21
fi
for axis in wind_{u,v}_component_10m;do
 for y in {1996..2021};do echo "$axis year_$y extra";done
 for i in {904..974};do echo "$axis chunk_$i cells";done
done | xargs -P 7 -n3 bash -ec '
 for delay in 1 5 12;do
   node --max-old-space-size=160 receive.mjs "$0" "$1" "$2" && exit 0
   sleep "$delay"
 done
 exit 1'
