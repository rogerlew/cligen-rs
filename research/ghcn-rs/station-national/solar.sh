#!/bin/bash
# Only USCRN Hourly02 data for stations in the frozen national inventory.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$1"
mkdir -p sun/{noaa,index}
awk -F, 'NR>1{print $1,substr($6,1,4),substr($7,1,4)}' sites.csv >sun/years
awk 'NR==FNR{a[$1]=$2" "$3;next} $1 in a{print $1,$2,a[$1]}' sun/years "$src/../solar-forcing/stations" >sun/roster
test "$(wc -l <sun/roster)" -eq 119
cd sun
export base=https://www.ncei.noaa.gov/pub/data/uscrn/products/hourly02
awk '{for(y=$3;y<=$4;y++)print y}' roster|sort -u|xargs -n1 -P6 bash -ec '
test -s "index/$0" || curl -fsSL --retry 4 --max-time 90 "$base/$0/" -o "index/$0"'
sed -n 's/^.*href="\(CRNH0203-[^"]*\.txt\)".*/\1/p' index/* >listed
awk 'NR==FNR{a[tolower($1)]=$1;next}
 {for(y=$3;y<=$4;y++){f=tolower("CRNH0203-"y"-"$2".txt");if(f in a)print $1,y,a[f]}}' listed roster >queue
test "$(wc -l <queue)" -gt 1800
awk '{print $2,$3}' queue|xargs -n2 -P "${SUN_JOBS:-6}" bash -ec '
 test -s "noaa/$1" && exit 0
 curl -fsSL --retry 4 --max-time 120 "$base/$0/$1" -o "noaa/$1.tmp"
 mv "noaa/$1.tmp" "noaa/$1"'
wc -l queue
