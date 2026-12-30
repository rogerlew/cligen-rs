#!/bin/bash
# Combined cache, alongside the original request-level PRISM metadata.
set -euo pipefail
cd "$(dirname "$0")/../../../docs/work-packages/20261230-ghcn-multivariate/raw"
for f in prism/grid tail;do
 digest=$(shasum -a 256 "$f.parquet" |cut -d' ' -f1)
 if [[ $f == tail ]];then
  from=2026-01-01
  fields='["tmin","tmax"]'
  dates=1
 else
  from=1996-01-01
  fields='["tmin","tmax","tdmean","ppt"]'
  dates=10958
 fi
 jq -n --arg sha "$digest" --arg first "$from" --argjson days "$dates" --argjson fields "$fields" \
 '{source:"PRISM Climate Group, Oregon State University",resolution_m:800,day_ending_utc:"12:00",first_date:$first,dates:$days,stations:1012,variables:$fields,sha256:$sha}' > "$f.json"
done
