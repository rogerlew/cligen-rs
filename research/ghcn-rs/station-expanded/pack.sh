#!/bin/bash
# Pack full 1996–2025 cells, remove only verified transient transports from this run.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH POLARS_MAX_THREADS=1
exe=$PWD/target/ghcn-rs/release/ghcn-expanded
cd docs/work-packages/20261230-ghcn-multivariate/raw
"$exe" grid
"$exe" donors
duckdb -list -bail :memory: <<'SQL'
CREATE TABLE cells AS FROM read_json_auto('grid/*.json');
SELECT IF(count(*)=1570 AND count(DISTINCT cell)=1570 AND bool_and(first_hour_since_1980=140256 AND hours=262992
 AND accumulation_shift=1 AND length(sha256)=64),'ok',error('grid coverage')) FROM cells;
COPY (SELECT sha256||'  grid/'||cell||'.parquet' FROM cells ORDER BY cell) TO 'cells.sha' (HEADER false);
SQL
shasum -a 256 -c --quiet cells.sha
# Only cells produced here have transient transports. Each directory is restricted to the six inputs.
cd era
for dir in {temperature_2m,dew_point_2m,wind_u_component_10m,wind_v_component_10m,shortwave_radiation,precipitation}_{year_*,chunk_*};do
 [[ -d $dir && ! -L $dir ]] || continue
 case "$dir" in
 temperature*|dew*) list=thermal;;
 *) list=cells;;
 esac
 awk -v d="$dir" '{print d"/"$1"_"$2}' "$list" |xargs -n100 rm -f --
done
