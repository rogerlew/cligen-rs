SET threads=10;
SET memory_limit='8GB';
CREATE TEMP TABLE evidence AS FROM 'q1/evidence.parquet';
SELECT if(count(*)=435708 AND count(DISTINCT(network,station,month,parameter))=435708
 AND countif(release_id IS DISTINCT FROM 'ghcn-v4-snotel-v3')=0,'pass',error('Q1 key or release mismatch')) AS q1_keys FROM evidence;

-- Q1 cannot disaggregate a policy label into its per-hour branches. Read those
-- branches only on eligible days. These counts never use prediction residuals.
CREATE TEMP TABLE s_routes AS
WITH h AS (SELECT station,local_date,moisture_route,air_method,rain_method,rain_flags,speed_method,
 prolonged_zero,coalesce(pulse_rejected,false) AS rejected FROM s.hourly JOIN s.stations USING(station)
 LEFT JOIN (SELECT station,local_date,pulse_rejected FROM s.controls WHERE pulse_rejected) USING(station,local_date)
 WHERE local_date>=first_local AND local_date+INTERVAL 23 HOUR<=last_local)
SELECT station,month(local_date) AS month,count(*) AS n,
 countif(moisture_route IN (5,7) AND air_method=0) AS r5_air,
 countif(moisture_route IN (5,7) AND air_method<>0) AS r5_outage,
 countif(moisture_route=6 AND air_method=0) AS r6_air,
 countif(moisture_route=6 AND air_method<>0) AS r6_outage,
 countif(moisture_route=7) AS guard_switch,
 countif(speed_method=2) AS n2,countif(speed_method=4) AS n4,countif(speed_method=7) AS n7,
 countif(NOT rejected AND rain_flags&4<>0 AND rain_method=7) AS p7,countif(NOT rejected AND rain_flags&4<>0 AND rain_method=8) AS p8,
 countif(prolonged_zero) AS zero_run
FROM h GROUP BY 1,2;

CREATE TEMP TABLE g_routes AS
SELECT station,month(local_date) AS month,count(*) AS n,
 countif(fill_mask&2<>0 AND thermo_flags&16=0 AND thermo_flags&8=0) AS h_rh,
 countif(fill_mask&4<>0 AND thermo_flags&16=0 AND thermo_flags&8=0) AS h_td
FROM g.hourly JOIN g.stations USING(station)
WHERE local_date>=first_local AND local_date+INTERVAL 23 HOUR<=last_local GROUP BY 1,2;

-- The prior date can change membership even if all current-day hours are direct.
CREATE TEMP TABLE antecedents AS
 WITH pairs AS (SELECT network,station,local_date,precip_mm,
 lag(precip_mm) OVER w AS prior,lag(rain_fills) OVER w AS prior_fills
 FROM q0_daily WINDOW w AS (PARTITION BY network,station ORDER BY local_date))
 SELECT network,station,month(local_date) AS month,
 if(prior>0,'prev_wet','prev_dry') AS family,count(*) AS pairs,countif(prior_fills>0) AS changed_prior
 FROM pairs WHERE precip_mm IS NOT NULL AND prior IS NOT NULL GROUP BY 1,2,3,4;

CREATE TEMP TABLE routes AS
WITH sensors AS (SELECT station,min(solar_source) sensor FROM s.hourly GROUP BY station
 HAVING count(DISTINCT solar_source)<=1),
 metadata AS (SELECT 'SNOTEL' AS network,station,state,prism,sensor FROM s.stations JOIN sensors USING(station)
 UNION ALL SELECT 'GHCN',station,state,prism,NULL FROM g.stations)
SELECT e.*,m.state,m.prism,m.sensor,coalesce(changed_prior,0) AS prior_filled,pairs,s.* EXCLUDE(station,month,n),g.h_rh,g.h_td,
 if(e.network='GHCN',g.n,s.n) AS route_hours
FROM evidence e JOIN metadata m USING(network,station) LEFT JOIN antecedents USING(network,station,month,family)
LEFT JOIN s_routes s ON e.network='SNOTEL' AND s.station=e.station AND s.month=e.month
LEFT JOIN g_routes g ON e.network='GHCN' AND g.station=e.station AND g.month=e.month;

SELECT if(count(*)=435708 AND countif(route_hours IS NULL OR
 (family IN ('air','rain','rh','dew','solar','wind') AND eligible_hours<>route_hours)
 OR (network='SNOTEL' AND family='wind' AND n2+n4+n7<>eligible_hours-raw_hours)
 OR (family IN ('prev_wet','prev_dry') AND sample_n IS DISTINCT FROM coalesce(pairs,0))
 OR (family='solar' AND solar_routes[5]>0 AND sensor IS NULL))=0,'pass',error('hourly route mismatch')) AS eligible_routes FROM routes;

CREATE TEMP TABLE mapped AS
WITH context AS (SELECT *,network='SNOTEL' AS sn, family='rh' AS rh,
 family='solar' AS solar,family='wind' AS wind,parameter='daily_precip_mm' AS amount,
 CASE WHEN wind THEN eligible_hours-raw_hours ELSE filled_hours+outside_hours+prior_filled END AS changed,
 CASE WHEN sn THEN 's-s8-' ELSE 'g-'||lower(archive_method)||'-' END AS air_id
 FROM routes),
 selected AS (SELECT *,
 list_filter([
 if(family='air' AND changed>coalesce(companion_hours,0),air_id||substr(parameter,2,3),NULL),
 if(NOT sn AND prism AND rh AND h_rh>0,'g-h9-rh',NULL),
 if(NOT sn AND prism AND family='dew' AND h_td>0,'g-h9-td',NULL),
 if(rh AND r5_air>0,'s-r5-air',NULL),if(rh AND r5_outage>0,'s-r5-outage',NULL),
 if(rh AND r6_air>0,'s-r6-air',NULL),if(rh AND r6_outage>0,'s-r6-outage',NULL),
 if(wind AND n2>0,'s-n2',NULL),if(wind AND n4>0,'s-n4',NULL),
 if(amount AND p7>0,if(state='AK','s-p7-ak','s-p7-conus'),NULL),
 if(amount AND p8>0,'s-p8-conus',NULL),
 if(solar AND solar_routes[2]>0,'g-s2',NULL),
 if(solar AND solar_routes[3]>0,'g-f4',NULL),
 if(solar AND solar_routes[4]>0,'g-f0',NULL),
 if(solar AND solar_routes[5]>0,'s-l3-'||lower(sensor),NULL),
 if(solar AND solar_routes[6]>0 AND (sensor IS NULL OR sensor='SRADV'),'s-l5-sradv',NULL),
 if(solar AND solar_routes[6]>0 AND (sensor IS NULL OR sensor='SWINV'),'s-l5-swinv',NULL)
 ],lambda x:x IS NOT NULL) AS receipt_ids,
 list_filter([
 if(changed>0 AND companion_hours>0,'Companion-derived values have no separate independent error estimate.',NULL),
 if(NOT sn AND family IN ('rh','dew') AND outside_hours>0,'The internal gap test cannot establish performance beyond the sensor record.',NULL),
 if(NOT sn AND family IN ('rh','dew') AND NOT prism AND changed>0,'The PRISM-free taper has no matching first-time Alaska or Hawaii station cohort.',NULL),
 if(sn AND family='dew' AND changed>0,'Direct dew-point testing covered only 512 hours at Porter Canyon. Transfer remains unknown.',NULL),
 if(wind AND NOT sn AND changed>0,'No independent station validation for the GHCN wind reconstruction. W5G scores are developmental.',NULL),
 if(wind AND n7>0,'N7 startup evidence comes from simulated scarcity at established stations.',NULL),
 if(sn AND bit_value=8 AND changed>0,'Daily gauge totals do not validate hourly storm timing.',NULL),
 if(sn AND bit_value=8 AND rejected_days>0,'An isolated daily pulse was rejected. The replacement policy lacks a matching test.',NULL),
 if(sn AND bit_value=8 AND adjusted_hours>0,'Porter Canyon hourly reconciliation has no independent validation.',NULL),
 if(NOT sn AND bit_value=8 AND changed>0,'The GHCN reconstruction uses daily or subdaily constraints where available. No independent score applies to this monthly statistic.',NULL),
 if(parameter='mx30_mm_h',correction_method||' estimates a 30-minute rate. No independent subhourly score applies to this station.',NULL)
 ],lambda x:x IS NOT NULL) AS unsupported
 FROM context)
SELECT network,station,month,parameter,receipt_ids,
 CASE WHEN len(receipt_ids)>0 AND (len(unsupported)>0 OR contains(parameter,'_sd_') OR rh) THEN 'partial'
 WHEN len(receipt_ids)>0 THEN 'linked'
 WHEN changed=0 AND parameter<>'mx30_mm_h' THEN 'observed' ELSE 'unavailable' END AS status,
 list_concat(unsupported,list_filter([
 if(len(receipt_ids)>0 AND contains(parameter,'_sd_'),'The test measures the inputs to variability, not their standard deviation.',NULL),
 if(len(receipt_ids)>0 AND rh,'Hourly RH tests do not measure daily extrema.',NULL),
 if(len(receipt_ids)>0 AND sn AND solar AND sensor IS NULL,'No local sensor history. The two validation cohorts used different instruments.',NULL),
 if(rh AND guard_switch>0,'Guarded R5 switched to R6 on flagged air readings.',NULL),
 if((rh OR family='dew') AND zero_run>0,'Reported zero humidity persisted for at least 24 hours.',NULL),
 if(wind AND raw_hours>vector_hours,'Some speeds lack a paired vector. Evidence here concerns speed.',NULL),
 if(prior_filled>0,prior_filled||' eligible transitions have a reconstructed preceding day. Coverage counts describe current days.',NULL),
 if(reviewed_hours>0,'The archive flags '||reviewed_hours||' contributing hours for review.',NULL)
 ],lambda x:x IS NOT NULL)) AS limitations
FROM selected;
