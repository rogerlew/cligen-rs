-- An independent reader with complete station histories from both splits.
.bail on
SET threads=4;
CREATE TEMP VIEW packed AS SELECT * FROM read_parquet([
 'confirm/bounded-linear/GHCN-USW00093729.parquet',
 'confirm/bounded-linear/SNOTEL-911-WA-SNTL.parquet',
 'dev/bounded-linear/GHCN-USW00000209.parquet',
 'dev/bounded-linear/SNOTEL-2170-NV-SNTL.parquet']);
COPY (SELECT station,date,valid_hours,wet_hours,lit_hours,direction_hours,
 [tmin_c,tmax_c,dewmin_c,dewmax_c,wind_max_ms] AS refs,precip_total_mm,solar_mj_m2,
 [hex(temp_q8),hex(rh_q8),hex(dew_q8),hex(precip_q8),hex(speed_q8),hex(solar_q8),hex(direction_q8)] AS codes,
 hex(exact_hours) AS exact_hex FROM packed ORDER BY station,date) TO 'packed.jsonl' (FORMAT JSON);
COPY (SELECT station,local_date AS date,
 list([temp_c,rh_pct,dew_c,precip_mm,wind_ms,solar_j_m2,wind_deg] ORDER BY utc_start) AS hourly
 FROM (FROM g.hourly WHERE station IN ('USW00000209','USW00093729')
 UNION ALL BY NAME FROM s.hourly WHERE station IN ('2170:NV:SNTL','911:WA:SNTL'))
 GROUP BY 1,2 ORDER BY 1,2) TO 'native.jsonl' (FORMAT JSON);
