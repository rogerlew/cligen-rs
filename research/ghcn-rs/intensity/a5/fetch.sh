#!/bin/bash
set -euo pipefail
export LC_ALL=C
export url=https://www.ncei.noaa.gov/pub/data/uscrn/products/subhourly01
cd "$1/noaa"
seq 2006 2018 | xargs -P 6 -n1 bash -c '
 set -e; test -s "$1.idx" || { curl -fsSL --retry 3 "$url/$1/" -o "$1.part" && mv "$1.part" "$1.idx"; }
' _
for y in {2006..2018}; do
  awk -F'"' -v y="$y" '/href="CRNS0101-05-/{name=$2;getline;getline;gsub(/<[^>]+>/,"");print y,name,$0}' "$y.idx"
done > manifest
awk 'NR==FNR{use[substr($2,18)]=1;next} (substr($2,18) in use)' "$2/noaa/manifest" manifest > selected
awk '{bytes+=$3}END{print NR,bytes}' selected
xargs -n3 -P "${JOBS:-12}" bash -c '
 set -euo pipefail
 [[ $2 =~ ^CRNS0101-05-$1-[A-Za-z0-9_.+-]+\.txt$ && $3 =~ ^[0-9]+$ ]] || exit 12
 if [[ ! -s $2.gz ]]; then
   curl -fsSL --max-time 180 --retry 5 --retry-all-errors "$url/$1/$2" -o "$2.tmp"
   test "$(wc -c < "$2.tmp")" -eq "$3" || { echo "length $2"; exit 1; }
   gzip -1nc "$2.tmp" >"$2.gz.part"
   mv "$2.gz.part" "$2.gz"
   rm "$2.tmp"
 fi
' _ <selected
