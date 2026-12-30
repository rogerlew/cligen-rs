#!/bin/bash
# Apply the station refit to the original v1 file only. Fresh builds use replay.sh.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH
exe=$PWD/target/ghcn-rs/release/ghcn-expanded
bash "$src/bind.sh"
cd docs/work-packages/20261230-ghcn-multivariate/raw
echo 'e433d6c3dfa6d3d3257cdf38d132bea9f154b2848939d08e9ae31e3645641072  output/weather.duckdb'|shasum -a256 -c -
POLARS_MAX_THREADS=1 "$exe" temple
mkdir -p revision/{wind,energy,artifacts}
ln -sfn ../obs revision/obs
ln -sfn ../thermal revision/thermal
db=revision/weather.duckdb
cp -c output/weather.duckdb "$db"
{ echo filename,digest; (cd "$src/..";shasum -a256 station-expanded/*.{sql,rs,sh,mjs})|awk '{print $2","$1}'; } >revision/code.csv
(
 cd revision
 {
 cat <<'SQL'
SET threads=1;
BEGIN;
SELECT IF(count(*)=0,'ok',error('rebuild dependents')) FROM links WHERE donor='USW00093984';
CREATE TEMP TABLE previous AS SELECT *,date_diff('hour',timestamp '1980-01-01',utc_start)::INT AS hr
 FROM hourly WHERE station='USW00093984' ORDER BY utc_start;
COPY (SELECT station,hr,wind_ms AS vector_speed_ms,wind_deg AS vector_dir_deg,wind_observed AS matched,
 era_direction FROM previous ORDER BY hr) TO 'wind/USW00093984.parquet' (FORMAT parquet);
COPY (SELECT hr AS hour,solar_j_m2 AS solar_energy,solar_method AS method,solar_donors AS calibration_sites,
 obs_solar_j_m2 FROM previous ORDER BY hr) TO 'energy/USW00093984.parquet' (FORMAT parquet);
DELETE FROM hourly WHERE station='USW00093984';
DELETE FROM daily WHERE station='USW00093984';
SQL
 sed 's/@first@/USW00093984/g;s/@last@/USW00093984/g' "$src/batch.sql"
 cat <<'SQL'
SELECT IF(count(*)=(SELECT count(*) FROM previous) AND bool_and(
 (p.obs_temp_c,p.obs_rh_pct,p.obs_dew_c,p.obs_wind_ms,p.obs_wind_deg,p.obs_solar_j_m2,p.wind_ms,p.wind_deg,p.solar_j_m2,
 p.wind_observed,p.era_direction,p.solar_method,p.solar_donors,p.outside_mask)
 IS NOT DISTINCT FROM
 (h.obs_temp_c,h.obs_rh_pct,h.obs_dew_c,h.obs_wind_ms,h.obs_wind_deg,h.obs_solar_j_m2,h.wind_ms,h.wind_deg,h.solar_j_m2,
 h.wind_observed,h.era_direction,h.solar_method,h.solar_donors,h.outside_mask)),'ok',error('preservation'))
 FROM previous p JOIN hourly h USING(station,utc_start);
DELETE FROM sources WHERE starts_with(source,'station-expanded/');
INSERT INTO sources SELECT NULL,filename,digest FROM 'code.csv';
UPDATE identity SET inputs_sha256=(SELECT sha256(string_agg(source||':'||sha256,chr(10) ORDER BY source)) FROM sources);
COMMIT;
CHECKPOINT;
SQL
 } | duckdb -list -bail weather.duckdb
)
duckdb -readonly -list -bail "$db" < "$src/temple.sql"
duckdb -readonly -list -bail "$db" < "$src/verify.sql"
(cd revision;shasum -a256 weather.duckdb >weather.duckdb.sha256)
mv "$db" output/weather.duckdb
mv "$db.sha256" output/weather.duckdb.sha256
