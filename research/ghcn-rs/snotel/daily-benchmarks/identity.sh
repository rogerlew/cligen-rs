#!/bin/bash
# From replay scratch, bind original and derived inputs without exporting private names.
set -euo pipefail
export LC_ALL=C
shasum -a256 visible.parquet keys.csv truth.csv native.csv coverage.csv support.csv
for dir in temperature/{masked,controls,key,suppressed/{controls,pred,s8}} wind/{blocks,masked,key,pred} solar/{key,shift/{blocks,masked,pred,external}};do
 digest=$(shasum -a256 "$dir"/*.parquet | shasum -a256 | cut -d' ' -f1)
 echo "$digest  $dir/"
done
shasum -a256 temperature/stations.parquet wind/stations.parquet solar/{,start/}stations.parquet
