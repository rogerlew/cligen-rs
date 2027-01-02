.bail on
-- This session runs read-only with just the database in its directory.
SET threads=1;
SELECT if(count(*)=50 AND sum(span_hours)=11512696 AND sum(whole_years_in_span)=1240,
 'pass',error('roster')) AS roster FROM stations;
SELECT if(count(*)=600 AND count(wet_skew)=600 AND count(mx30_mm_h)=600
 AND count(rhmin_pct)=600 AND count(rhmax_pct)=600 AND min(complete_months)=20 AND sum(complete_months)=15690,
 'pass',error('monthly')) AS parameters FROM monthly;
SELECT if(count(*)=600 AND max(abs(total-1))<1e-12 AND sum(n)=11512696 AND sum(measured)=8989592,
 'pass',error('wind')) AS wind FROM (SELECT station,month,sum(samples) n,sum(frequency) total,
 sum(observed_hours) measured FROM wind_sectors GROUP BY ALL);
SELECT if(count(*)=479732 AND countif(hours_in_span=24)=479650
 AND countif(month(local_date)=2 AND day(local_date)=29)=321
 AND countif((hours_in_span=24) IS DISTINCT FROM (rhmin_pct IS NOT NULL AND dew_c IS NOT NULL
 AND tmin_c IS NOT NULL AND tmax_c IS NOT NULL AND solar_mj_m2 IS NOT NULL AND precip_mm IS NOT NULL AND wind_ms IS NOT NULL))=0,
 'pass',error('daily')) AS dates FROM daily;
SELECT if(count(*)=11512696 AND count(obs_temp_c)=11467429 AND count(obs_dew_c)=11460401
 AND count(obs_rh_pct)=11464425 AND count(obs_precip_mm)=10850993
 AND count(obs_wind_ms)=11450175 AND count(obs_wind_deg)=9779304
 AND countif(review_mask<>0)=209 AND countif(era_direction)=1401
 AND countif((review_mask&8)<>0)=36 AND countif((review_mask&1)<>0)=30
 AND countif((review_mask&2)<>0)=19 AND countif((review_mask&4)<>0)=156
 AND countif(((fill_mask&1)<>0)<>(obs_temp_c IS NULL OR review_mask&1<>0)
 OR ((fill_mask&2)<>0)<>(obs_rh_pct IS NULL OR review_mask&2<>0)
 OR ((fill_mask&4)<>0)<>(obs_dew_c IS NULL OR review_mask&4<>0)
 OR ((fill_mask&8)<>0)<>(obs_precip_mm IS NULL OR review_mask&8<>0)
 OR ((fill_mask&16)<>0)=wind_observed OR (wind_observed AND era_direction)
 OR (wind_ms>0 AND wind_deg IS NULL))=0,'pass',error('support')) AS masks FROM hourly;
SELECT if(count(*)=600 AND max(abs(lo-rhmin_pct))<1e-10 AND max(abs(hi-rhmax_pct))<1e-10
 AND max(abs(r-daily_precip_mm))<1e-10,'pass',error('daily pooling')) AS pooling
 FROM (SELECT station,month(local_date) AS month,avg(low) lo,avg(high) hi,avg(p) r
 FROM (SELECT station,local_date,min(rh_pct) low,max(rh_pct) high,sum(precip_mm) p FROM hourly
 GROUP BY station,local_date HAVING count(*)=24) GROUP BY ALL) JOIN monthly USING(station,month);
COPY (SELECT station,first_local,last_local,whole_years_in_span,air_model,span_hours,
 x.* EXCLUDE(station) FROM stations JOIN (SELECT station,sum(complete_days) AS full_days,
 sum(t_fills) AS temp_fills,sum(dew_fills) AS dew_fills,sum(rh_fills) AS rh_fills,
 sum(rain_fills) AS rain_fills,sum(wind_fills) AS wind_fills,sum(reviewed) AS review_hours
 FROM support GROUP BY station) x USING(station) ORDER BY station) TO 'coverage.csv' (HEADER);
COPY (WITH changes AS (UNPIVOT monthly_change ON COLUMNS(* EXCLUDE(station,month)) INTO NAME field VALUE delta)
 SELECT field,count(*) AS n,round(avg(delta),8) AS mean_change,round(avg(abs(delta)),8) AS mean_absolute_change,
 round(max(abs(delta)),8) AS max_absolute_change FROM changes GROUP BY field ORDER BY field) TO 'changes.csv' (HEADER);
COPY (SELECT station,count(*) AS n,bit_xor(hash(h)) AS hourly_digest FROM hourly h GROUP BY station ORDER BY station)
 TO 'hourly-checks.csv' (HEADER);
