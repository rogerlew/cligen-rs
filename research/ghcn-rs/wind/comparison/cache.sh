#!/bin/bash
# Optional cache miss. This uses the installed standalone OM data decoder.
set -euo pipefail
export PATH="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
src=$(cd "$(dirname "$0")" && pwd)
cd "$1"
test -s points && test ! -e weather.parquet || exit 2
cp "$src/receive.mjs" .
for chunk in chunk_904 year_2019 year_2020 year_2021; do
 for field in temperature_2m dew_point_2m precipitation shortwave_radiation; do
   echo "$field $chunk"
 done
done |xargs -n2 -P8 node receive.mjs
rustc -O --edition 2024 "$src/weather.rs" -o pack
./pack | duckdb -no-agent -bail -csv :memory: "COPY (select * from read_json('/dev/stdin',format='newline_delimited',columns={station:'VARCHAR',field:'VARCHAR',x:'FLOAT[]'}) order by station,field) to 'weather.parquet' (format parquet,compression zstd)"
printf '{"source":"Copernicus ERA5 via Open-Meteo nearest","clock":"UTC 2019-01-01 00 through 2022-01-01 11","interval_end":["precipitation","shortwave_radiation"],"sha256":"%s"}\n' "$(shasum -a256 weather.parquet |cut -c1-64)" >weather.json
