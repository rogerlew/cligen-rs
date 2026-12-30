#!/bin/bash
set -euo pipefail
export LC_ALL=C
echo field,source,sha256 > predictors.csv
for dir in grid rain/grid cache/solar cache/wind cache/humidity prism dew rain/prism/station rain/prism/time;do
 shasum -a256 "$dir"/*.json |awk -v d="$dir" '{sub(/.*\//,"",$2);print d","$2","$1}' >>predictors.csv
done
shasum -a256 rain/precip.parquet kg.bin factors.csv |awk '{print "reference,"$2","$1}' >>predictors.csv
