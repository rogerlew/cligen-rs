.bail on
SET threads=1;
BEGIN TRANSACTION;
SELECT if((SELECT schema_id FROM identity)='snotel-climate-v2' AND count(*)=1,'pass',error('unexpected archive')) AS version
 FROM stations WHERE sid=155 AND station='2170:NV:SNTL' AND fullhart_factor=mx30_factor;
CREATE TEMP TABLE reconciliation AS SELECT * FROM 'input.parquet' JOIN 'result.parquet' USING(t);
CREATE TABLE porter_daily AS WITH assembled AS (
 SELECT date '1980-01-01'+t//24 AS local_date,count(direct) AS direct_hours,sum(direct) AS direct_mm,
 sum(amount) AS final_mm,min(action) AS action,countif(method IN (9,10)) AS adjusted_hours,
 bit_or(old_flags) AS prior_flags FROM reconciliation GROUP BY 1)
 SELECT '2170:NV:SNTL' AS station,local_date,p1,q1,p2,q2,prior_mm,prior_flags,
 direct_hours,direct_mm,final_mm,action,adjusted_hours FROM assembled JOIN 'days.parquet' USING(local_date)
 ORDER BY local_date;
UPDATE hourly h SET precip_mm=r.amount,obs_precip_mm=r.direct,rain_grade=r.grade,rain_method=r.method,rain_flags=r.flags,
 fill_mask=(h.fill_mask&247)+if(r.method<>0,8,0),
 review_mask=(h.review_mask&247)+if(r.amount>50 OR r.direct>50,8,0)
 FROM reconciliation r WHERE h.sid=155 AND h.t=r.t;
INSERT INTO methods VALUES ('rain_method',9,'Porter direct reduced to primary daily control'),
 ('rain_method',10,'Porter supplement to primary daily control'),
 ('rain_method',11,'Porter missing hour with exhausted daily budget');
INSERT INTO diagnostics VALUES ('rain_flags',16,'Porter daily reconciliation applied'),
 ('rain_flags',32,'Porter supplement timed by nondecreasing gauge brackets');
UPDATE stations SET rain_model='P8/P7 + Porter daily PRCP::1' WHERE sid=155;
.read aggregates.sql
UPDATE daily d SET precip_mm=n.precip_mm,max_hour_mm=n.max_hour_mm,rain_fills=n.rain_fills,reviewed=n.reviewed
 FROM new_daily n WHERE d.station=n.station AND d.local_date=n.local_date;
UPDATE support s SET month_peak_mm=n.month_peak_mm,rain_fills=n.rain_fills,reviewed=n.reviewed
 FROM new_support n WHERE s.station=n.station AND s.y=n.y AND s.m=n.m;
UPDATE annual a SET rain_fills=n.rain_fills FROM new_annual n WHERE a.station=n.station AND a.y=n.y;
UPDATE monthly m SET daily_precip_mm=n.daily_precip_mm,wet_days=n.wet_days,wet_mm=n.wet_mm,
 wet_sd_mm=n.wet_sd_mm,wet_skew=n.wet_skew,wet_antecedents=n.wet_antecedents,dry_antecedents=n.dry_antecedents,
 wet_after_wet=n.wet_after_wet,wet_after_dry=n.wet_after_dry,mx1_mm_h=n.mx1_mm_h,mx30_mm_h=n.mx30_mm_h
 FROM new_monthly n WHERE m.station=n.station AND m.month=n.month;
UPDATE observed_monthly m SET daily_precip_mm=n.daily_precip_mm,wet_days=n.wet_days,wet_mm=n.wet_mm,
 wet_sd_mm=n.wet_sd_mm,wet_skew=n.wet_skew,wet_after_wet=n.wet_after_wet,wet_after_dry=n.wet_after_dry,
 mx30_mm_h=n.mx30_mm_h,rain_days=n.rain_days,complete_rain_months=n.complete_rain_months
 FROM new_observed_monthly n WHERE m.station=n.station AND m.month=n.month;
UPDATE identity SET schema_id='snotel-climate-v3';
COMMIT;
CHECKPOINT;
