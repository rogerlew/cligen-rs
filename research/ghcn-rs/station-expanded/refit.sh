#!/bin/bash
# Refit all reviewed stations and their direct thermal dependents. Donors
# contribute raw reports only, so the dependency graph stops after one hop.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH
export RAYON_NUM_THREADS=${RAYON_NUM_THREADS:-8} POLARS_MAX_THREADS=1
exe=$PWD/target/ghcn-rs/release/ghcn-expanded
bash "$src/bind.sh"
cd docs/work-packages/20261230-ghcn-multivariate/raw
original=$(shasum -a256 output/weather.duckdb | cut -d' ' -f1)
case "$original" in
 e433d6c3dfa6d3d3257cdf38d132bea9f154b2848939d08e9ae31e3645641072|7cf07ff6d9eb4b5037a145e45d1672f544c292666cab5df71530ad2992b52418) ;;
 *) echo 'Expected the original or Temple-only database. For a fresh build use replay.sh.' >&2; exit 1;;
esac
mkdir -p refit/{wind,energy}
ln -sfn ../obs refit/obs
ln -sfn ../thermal refit/thermal
cp "$src/sensor-review.csv" refit/
duckdb -list -readonly -bail output/weather.duckdb <<'SQL'
CREATE TEMP TABLE affected AS SELECT DISTINCT station FROM 'refit/sensor-review.csv'
UNION SELECT station FROM links WHERE donor IN (SELECT station FROM 'refit/sensor-review.csv');
SELECT IF(count(*)=21,'ok',error('affected stations')) FROM affected;
COPY (FROM affected ORDER BY station) TO 'refit/sites' (HEADER false);
SQL
time "$exe" refit
db=refit/weather.duckdb
cp -c output/weather.duckdb "$db"
{ echo filename,digest; (cd "$src/..";shasum -a256 station-expanded/*.{sql,rs,sh,mjs,csv})|awk '{print $2","$1}'; } >refit/code.csv
(
 cd refit
 {
 cat <<'SQL'
SET threads=1;
SET memory_limit='5GB';
BEGIN;
CREATE TABLE sensor_review AS FROM 'sensor-review.csv' ORDER BY station,begin_utc;
SET VARIABLE files=(SELECT list(column0 ORDER BY column0) FROM read_csv('sites',header=false));
CREATE TEMP TABLE previous AS SELECT *,date_diff('hour',timestamp '1980-01-01',utc_start)::INT AS hr
 FROM hourly WHERE station IN getvariable('files') ORDER BY station,utc_start;
SQL
 while read -r id; do
  [[ "$id" =~ ^USW[0-9]{8}$ ]] || exit 1
  cat <<SQL
COPY (SELECT station,hr,wind_ms AS vector_speed_ms,wind_deg AS vector_dir_deg,wind_observed AS matched,
 era_direction FROM previous WHERE station='$id' ORDER BY hr) TO 'wind/$id.parquet' (FORMAT parquet);
COPY (SELECT hr AS hour,solar_j_m2 AS solar_energy,solar_method AS method,solar_donors AS calibration_sites,
 obs_solar_j_m2 FROM previous WHERE station='$id' ORDER BY hr) TO 'energy/$id.parquet' (FORMAT parquet);
SQL
 done < sites
 echo "DELETE FROM hourly WHERE station IN getvariable('files'); DELETE FROM daily WHERE station IN getvariable('files');"
 sed '1d;s/@first@/sensor refit/g' "$src/batch.sql"
 cat <<'SQL'
SELECT IF(count(*)=(SELECT count(*) FROM previous) AND bool_and(
 (p.obs_temp_c,p.obs_rh_pct,p.obs_dew_c,p.obs_wind_ms,p.obs_wind_deg,p.obs_solar_j_m2,p.wind_ms,p.wind_deg,p.solar_j_m2,
 p.wind_observed,p.era_direction,p.solar_method,p.solar_donors,p.outside_mask)
 IS NOT DISTINCT FROM
 (h.obs_temp_c,h.obs_rh_pct,h.obs_dew_c,h.obs_wind_ms,h.obs_wind_deg,h.obs_solar_j_m2,h.wind_ms,h.wind_deg,h.solar_j_m2,
 h.wind_observed,h.era_direction,h.solar_method,h.solar_donors,h.outside_mask)
 AND (r.station IS NOT NULL OR (p.review_mask=h.review_mask AND p.fill_mask=h.fill_mask
 AND (p.temp_c=h.temp_c OR (h.fill_mask&1)<>0)
 AND (p.dew_c=h.dew_c OR ((h.fill_mask|h.outside_mask)&4)<>0)
 AND (p.rh_pct=h.rh_pct OR ((h.fill_mask|h.outside_mask)&2)<>0)))),
 'ok',error('preservation'))
 FROM previous p JOIN hourly h USING(station,utc_start)
 LEFT JOIN sensor_review r ON p.station=r.station AND p.utc_start>=r.begin_utc AND p.utc_start<r.end_exclusive_utc;
DELETE FROM sources WHERE starts_with(source,'station-expanded/');
INSERT INTO sources SELECT NULL,filename,digest FROM 'code.csv';
UPDATE identity SET inputs_sha256=(SELECT sha256(string_agg(source||':'||sha256,chr(10) ORDER BY source)) FROM sources);
COMMIT;
CHECKPOINT;
SQL
 } | duckdb -list -bail weather.duckdb
)
for check in temple sensors verify;do duckdb -readonly -list -bail "$db" < "$src/$check.sql";done
(cd refit;shasum -a256 weather.duckdb >weather.duckdb.sha256)
mv "$db" output/weather.duckdb
mv "$db.sha256" output/weather.duckdb.sha256
