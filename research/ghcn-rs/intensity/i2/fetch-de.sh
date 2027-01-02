#!/bin/bash
set -euo pipefail
export LC_ALL=C
src=$(cd "$(dirname "$0")" && pwd)
base=https://opendata.dwd.de/climate_environment/CDC/observations_germany/climate
cd "$1/dwd"
rustc --edition 2024 -O "$src/select.rs" -o select
./select >selected
mkdir -p data
awk -F_ -v b="$base" '
 FILENAME==ARGV[1]{split($0,f," ");s[f[1]]=1;next}
 !($3 in s){next}
 /^stundenwerte/ && $4<=20190101 && $5>=20251231{print b"/hourly/air_temperature/historical/"$0;next}
 /^1minuten/{print b"/1_minute/precipitation/historical/"substr($4,1,4)"/"$0}
' selected rain-files air-files >urls
test "$(wc -l <urls)" -eq 2040
while read -r url;do
 file=data/${url##*/}
 if [[ ! -s $file ]];then echo "$url -o $file";fi
done <urls >pending
if [[ -s pending ]];then
 xargs -n 120 -P 10 curl -fsSL --max-time 90 --remove-on-error --retry 4 <pending
fi
while read -r url;do test -s "data/${url##*/}";done <urls
# Validate the sample clock independently from the rain gauge.
for file in data/stundenwerte_TU_*.zip; do
  unzip -p "$file" 'Metadaten_Parameter*.txt' | awk -F';' '
    $5=="TT_TU" && $2<=20190101 && ($3=="" || $3>=20251231) && $9=="Stundenwerte in UTC" {n++}
    END{exit n!=1}'
done
