#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../../docs/work-packages/20261230-ghcn-multivariate/raw"
sed 's/i+=10/i+=16/;s/i+10/i+16/' "$src/../station-reconstruction/receive.mjs" >era/receive.mjs
awk -F, 'NR>1{print int(($2+90)*4+0.5),int(($3+180)*4+0.5)}' sites.csv|sort -u >era/targets
awk -F, 'NR>1&&$7!="precipitation"{print int(($4+90)*4+0.5),int(($5+180)*4+0.5)}' edges.csv|sort -u|grep -vxFf era/targets >era/neighbors
for group in targets neighbors;do
 : >"era/new-$group"
 while read -r y x;do
 key=${y}_$x
 if [[ -s grid/$key.parquet && -s grid/$key.json ]];then continue;fi
 if [[ -s national/grid/$key.parquet ]] && { [[ $group == neighbors ]] || grep -qxF "$y $x" national/era/targets; };then
   for ext in parquet json;do ln -sfn "../national/grid/$key.$ext" grid/;done
 else echo "$y $x" >>"era/new-$group"
 fi
 done <"era/$group"
done
wc -l era/{targets,neighbors,new-*}
