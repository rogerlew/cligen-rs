#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../../docs/work-packages/20261230-ghcn-multivariate/raw"
mkdir -p sun/{noaa,index}
for d in index noaa;do
 for f in "$PWD"/national/sun/$d/*;do [[ -s sun/$d/${f##*/} ]] || ln -s "$f" "sun/$d/";done
done
sed -e "s|^src=.*|src=$src|" -e 's/-eq 119/-eq 141/' "$src/../station-national/solar.sh" > sun/get.sh
bash sun/get.sh "$PWD"
