.bail on
SET threads=1;
CREATE TEMP VIEW site AS FROM hourly WHERE sid=155;
SELECT if((SELECT schema_id FROM identity)='snotel-climate-v3' AND (SELECT count(*) FROM site)=96432
 AND count(*)=96432 AND count(DISTINCT t)=96432 AND count(obs_precip_mm)=85270 AND countif(rain_grade=3)=85155
 AND countif(rain_grade=1)=115 AND abs(sum(obs_precip_mm)-2734.564)<1e-7 AND countif(
 obs_precip_mm IS DISTINCT FROM direct OR rain_grade IS DISTINCT FROM grade OR rain_flags IS DISTINCT FROM flags
 OR precip_mm IS DISTINCT FROM amount OR rain_method IS DISTINCT FROM method OR precip_mm<0 OR NOT isfinite(precip_mm)
 OR rain_flags&8<>0 OR review_mask&8<>0 OR outside_mask&8<>0 OR (fill_mask&8<>0)<>(rain_method<>0)
 OR (rain_method=0)<>(obs_precip_mm IS NOT DISTINCT FROM precip_mm)
 OR (rain_method=11 AND (direct IS NOT NULL OR amount<>0 OR action NOT IN ('matched','scaled')))
 OR (rain_method=9 AND amount>=direct) OR (rain_method=10 AND amount<=coalesce(direct,0))
 OR (action='prior' AND (old_method<>method OR old_flags<>flags OR amount<>old_mm))
 OR (flags&32<>0)<>(action='gauge') OR (flags&16<>0)<>(action IN ('grid','gauge','uniform','era','scaled')))=0,
 'pass',error('rain lineage')) AS hourly_lineage FROM site JOIN 'input.parquet' USING(t) JOIN 'result.parquet' USING(t);
SELECT if(count(*)=4018 AND count(p.p1)=4016 AND count(p.p2)=4011 AND countif(abs(p.p1-p.prior_mm)>1e-7)=997
 AND countif(direct_hours=24)=3522 AND countif(direct_hours=24 AND abs(direct_mm-p.p2)>1e-7)=5
 AND countif(direct_hours=0)=463 AND countif(p.p1 IS NULL AND direct_hours=24 AND final_mm=0 AND p.p2=0)=2
 AND countif(p.p1 IS DISTINCT FROM d.p1 OR p.q1 IS DISTINCT FROM d.q1 OR p.p2 IS DISTINCT FROM d.p2
 OR p.q2 IS DISTINCT FROM d.q2 OR p.prior_mm IS DISTINCT FROM d.prior_mm OR p.p1 IS DISTINCT FROM c.reported_precip_mm
 OR abs(p.p1-final_mm)>1e-7 OR abs(final_mm-c.precip_mm)>1e-7 OR abs(final_mm-x)>1e-7
 OR c.precip_mm IS NULL OR c.max_hour_mm<>peak OR direct_hours<>n OR abs(direct_mm-obs)>1e-7
 OR c.rain_fills<>filled OR c.reviewed<>reviews OR p.adjusted_hours<>adjusted)=0,
 'pass',error('control mismatch')) AS daily_conservation
 FROM porter_daily p JOIN 'days.parquet' d USING(local_date) JOIN daily_controls c USING(station,local_date)
 JOIN (SELECT local_date,sum(precip_mm) x,max(precip_mm) peak,count(obs_precip_mm) n,sum(obs_precip_mm) obs,
 countif(fill_mask&8<>0) filled,countif(review_mask<>0) reviews,countif(rain_method IN (9,10)) adjusted FROM site GROUP BY 1) USING(local_date);
SELECT if(count(*)=132 AND sum(filled)=19246 AND countif(filled<>rain_fills OR peak<>month_peak_mm OR rev<>reviewed
 OR calendar_days<>complete_days)=0 AND (SELECT sum(rain_fills) FROM annual WHERE station='2170:NV:SNTL')=19246,
 'pass',error('support mismatch')) AS support_parity FROM support JOIN (
 SELECT station,year(local_date) y,month(local_date) m,max(precip_mm) peak,countif(fill_mask&8<>0) filled,
 countif(review_mask<>0) rev FROM site GROUP BY ALL) USING(station,y,m);
SELECT if(count(*)=12 AND sum(m.wet_days)=727 AND sum(o.rain_days)=3522 AND sum(m.complete_months)=132
 AND countif(abs(m.mx1_mm_h-x)>1e-9 OR abs(m.daily_precip_mm-avg_mm)>1e-9 OR m.wet_days<>wet
 OR abs(o.daily_precip_mm-raw_mm)>1e-9 OR o.wet_days<>wet_obs OR o.rain_days<>n)=0,
 'pass',error('monthly mismatch')) AS monthly_parameters FROM monthly m JOIN observed_monthly o USING(station,month)
 JOIN (SELECT station,m AS month,avg(month_peak_mm) x FROM support WHERE station='2170:NV:SNTL' GROUP BY ALL)
 USING(station,month) JOIN (SELECT station,month(local_date) AS month,avg(final_mm) avg_mm,countif(final_mm>0) wet,
 avg(direct_mm) FILTER(direct_hours=24) raw_mm,countif(direct_hours=24 AND direct_mm>0) wet_obs,countif(direct_hours=24) n
 FROM porter_daily GROUP BY ALL) USING(station,month);
COPY (SELECT action,count(*) AS days,countif(abs(p1-prior_mm)>1e-7) AS prior_conflicts,
 countif(abs(p1-final_mm)>1e-7) AS unresolved,sum(adjusted_hours) AS adjusted_hours,
 round(sum(prior_mm),3) AS prior_mm,round(sum(final_mm),3) AS final_mm FROM porter_daily GROUP BY action ORDER BY action)
 TO 'actions.csv' (HEADER);
COPY (SELECT year(local_date) AS y,count(*) AS days,count(p1) AS controls,countif(abs(p1-prior_mm)>1e-7) AS prior_conflicts,
 countif(abs(p1-final_mm)>1e-7) AS unresolved,countif(direct_hours=24) AS complete_direct,
 countif(action='uniform') AS uniform_days, round(sum(prior_mm),3) AS prior_mm,round(sum(final_mm),3) AS final_mm,
 round(sum(final_mm-prior_mm),3) AS delta_mm FROM porter_daily GROUP BY 1 ORDER BY 1) TO 'years.csv' (HEADER);
