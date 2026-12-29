.bail on
-- Time reads and reductions, including decoding, without terminal output
-- of individual hours. Use .timer to separate the statements.
.timer on
SELECT count(*),avg(rhmin_pct),avg(mx30_mm_h),avg(solar_mj_m2) FROM monthly;
SELECT count(*),avg(temp_c),avg(dew_c),avg(rh_pct),sum(precip_mm),sum(solar_j_m2),avg(wind_ms),avg(wind_deg)
 FROM hourly WHERE station='USW00025624';
SELECT count(*),avg(temp_c),avg(dew_c),avg(rh_pct),sum(precip_mm),sum(solar_j_m2),avg(wind_ms),avg(wind_deg)
 FROM hourly;
