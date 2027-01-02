-- Run from raw/ after assembly. Descriptive limits only. No grades or replacement.
.bail on
SET threads=3;
CREATE TEMP TABLE tails AS
 SELECT station,name,state,utc_start,local_date,
 temp_c,obs_temp_c,rh_pct,obs_rh_pct,dew_c,obs_dew_c,fill_mask,review_mask,thermo_flags,
 'grid/'||round((latitude+90)*4)::INT||'_'||round((longitude+180)*4)::INT||'.parquet' AS filename,
 date_diff('hour',timestamp '1980-01-01',utc_start) AS hr
 FROM hourly JOIN stations USING(station)
 WHERE temp_c>50 OR dew_c>40 OR dew_c< -80;
SET VARIABLE files=(SELECT list(DISTINCT filename) FROM tails);
CREATE TEMP TABLE comparison AS
 SELECT tails.* EXCLUDE(filename,hr),temperature_2m AS era_temp_c,dew_point_2m AS era_dew_c
 FROM tails JOIN read_parquet(getvariable('files'),filename=true) USING(filename,hr);
SELECT IF((SELECT count(*) FROM tails)=count(*),'ok',error('missing grid hours')) FROM comparison;
COPY (SELECT * FROM comparison ORDER BY station,utc_start) TO '../artifacts/extremes.csv' (HEADER);
SELECT station,count(*) AS hours,round(max(abs(temp_c-era_temp_c)),1) AS air_departure,
 round(max(abs(dew_c-era_dew_c)),1) AS dew_departure FROM comparison GROUP BY station ORDER BY 1;
