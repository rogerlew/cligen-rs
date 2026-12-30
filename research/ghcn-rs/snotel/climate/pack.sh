#!/bin/bash
set -euo pipefail
sn=$(cd "$(dirname "$0")/.." && pwd)
pa="$sn/../../../docs/work-packages/20261229-snotel"
ex="$CARGO_TARGET_DIR/release/examples"
v=$1
root=$PWD
mkdir -p "$v/reports"
cd "$v"
ln -sf ../panel.parquet stations.parquet
case "$v" in
 solar) pack=solar-grid;run=solar;step=grid;echo '3 5' >reports/policy.txt;;
 wind) pack=wind;run=wind-policy;step=grid;echo '2 4 2' >reports/policy.txt;;
 humidity) pack=humidity;run=humidity;step=validate-grid;ln -s ../grid airgrid;ln -s ../dew prism;;
esac
if [[ ! -e "$root/cache/$v" ]];then
 mkdir -p "$root/cache"
 cp ../era/"$v.cells" ../era/cells
 cp ../era/"$v.extra" ../era/extra
 ln -s ../era era
 if [[ $v = humidity ]];then ln -s "$pa-$v/raw" history;else ln -s "$pa-$v/raw/grid" history;fi
 "$ex/$pack" "$step"
 for f in "$pa-$v-validation/raw/grid/"*.json;do
   key=${f##*/};key=${key%.json}
   if grep -Fxq "${key/_/ }" ../cells;then
     ln -s "$f" "grid/$key.json";ln -s "${f%.json}.parquet" "grid/$key.parquet"
   fi
 done
 test "$(ls grid/*.json |wc -l)" -eq 479
 mv grid "$root/cache/$v"
fi
ln -s "../cache/$v" grid
time "$ex/$run" fill
