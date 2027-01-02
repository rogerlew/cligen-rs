#!/bin/bash
# Build non-comparator inputs from the pinned G and W5G fixtures and
# score only frozen W5G. Weather cache is created separately.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
d=$PWD/docs/work-packages
w=$d/20261228-wind
h=$d/20261228-wind-hybrid
g=${2:-$h/raw/guard}
prior=${3:-$w/raw}
export PATH="$d/20261226-ghcn/raw/hourly/national/bin:$PATH"
(cd "$prior";grep '  land$' "$w/artifacts/source.sha256"|shasum -a256 -c -)
(cd "$g";shasum -a256 -c "$h/artifacts/guard/forecasts.sha256" >/dev/null
 cd fixture; shasum -a256 -c "$h/artifacts/guard/inputs.sha256" >/dev/null)
cd "$1"
awk '$1!="USM00074455"' "$prior/land" >locations
NODE_PATH="$PWD/node_modules" node "$src/sites.cjs" locations >all.csv
awk '{print $1,$2,$3}' locations >points
sed "s|@G@|$g|g" "$src/select.sql" | duckdb -no-agent -csv -bail -readonly "$g/hybrid.duckdb"
if [[ -e weather.parquet ]];then
 bash "$src/stage.sh" "$PWD"
 cd data
 sed -e "/^-- @BEGIN@/,/^-- @END@/c\\
CREATE TEMP TABLE predictions AS FROM 'native.parquet';
" -e "s|@FILE@|native.json|" "$src/score.sql"|duckdb -no-agent -csv -bail :memory: >/dev/null
fi
