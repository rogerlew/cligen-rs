.bail on
SET threads=6;
SET memory_limit='6GB';
SELECT IF(count(*)=1 AND bool_and(schema_id='station-climate-v4' AND
 inputs_sha256=(SELECT sha256(string_agg(source||':'||sha256,chr(10) ORDER BY source)) FROM sources)),
 'ok',error('identity')) AS identity_check FROM identity;
SELECT IF(count(*)=1077 AND count(DISTINCT station)=1077 AND sum(span_hours)=213529709
 AND count(fullhart_factor)=1058 AND countif(mx30_method='I7')=19
 AND bool_and(joint_observed_hours+missing_joint_hours=span_hours AND first_local<=first_joint_observation
 AND last_local>=last_joint_observation AND isfinite(mx30_factor) AND mx30_factor>0),'ok',error('roster')) AS roster FROM stations;
CREATE TEMP TABLE audit AS SELECT station,count(*) AS n,min(utc_start) AS a,max(utc_start) AS b,
 countif(rain_ingest IN (1,2)) AS recovered,countif(rain_ingest=3) AS revised,count(obs_precip_mm) AS observed,countif(rain_gap>0) AS filled,countif(review_mask&8<>0) AS replaced,
 countif(rain_control=1) AS controlled,countif(rain_control=2) AS shifted,
 countif(temp_c IS NULL OR dew_c IS NULL OR rh_pct IS NULL OR solar_j_m2 IS NULL OR wind_ms IS NULL OR precip_mm IS NULL
 OR NOT isfinite(temp_c+dew_c+rh_pct+precip_mm+wind_ms+solar_j_m2) OR dew_c>temp_c OR rh_pct NOT BETWEEN 0 AND 100
 OR precip_mm<0 OR wind_ms<0 OR solar_j_m2<0 OR (wind_ms=0)<>(wind_deg IS NULL) OR wind_deg NOT BETWEEN 0 AND 360
 OR (fill_mask&outside_mask)<>0 OR (review_mask&(fill_mask|outside_mask))<>review_mask OR (outside_mask&8)<>0
 OR (fill_mask&8<>0)<>(rain_gap>0) OR (review_mask&8<>0)<>(rain_gap>0 AND obs_precip_mm IS NOT NULL)
 OR (rain_ingest=0 AND rain_gap=0 AND precip_mm IS DISTINCT FROM obs_precip_mm)
 OR (((fill_mask|outside_mask)&1)=0 AND temp_c IS DISTINCT FROM obs_temp_c)
 OR (((fill_mask|outside_mask)&2)=0 AND rh_pct IS DISTINCT FROM obs_rh_pct)
 OR (((fill_mask|outside_mask)&4)=0 AND dew_c IS DISTINCT FROM obs_dew_c)
 OR (solar_method='observed' AND solar_j_m2 IS DISTINCT FROM obs_solar_j_m2)
 OR (wind_observed AND (wind_ms<>obs_wind_ms OR (wind_ms>0 AND wind_deg IS DISTINCT FROM obs_wind_deg)))) AS bad
 FROM hourly GROUP BY station;
SELECT IF(count(*)=1077 AND sum(n)=213529709 AND sum(observed)=186446404 AND sum(filled)=sum(n-observed-recovered+replaced)
 AND sum(replaced)>=1531 AND sum(controlled)=(SELECT sum(missing_hours) FROM rain_windows WHERE route>0) AND sum(shifted)=0 AND sum(bad)=0
 AND bool_and(n=s.span_hours AND observed=e.measured AND filled=e.gaps+replaced-recovered
 AND a+offset_hours*interval 1 hour=first_local AND b+offset_hours*interval 1 hour=last_local),
 'ok',error('hourly integrity')) AS hourly_check FROM audit JOIN stations s USING(station)
 JOIN element_support e USING(station) WHERE e.element='precipitation';
SELECT IF(count(*)=8898006 AND countif(hours_in_span=24)=8895961 AND sum(hours_in_span)=213529709
 AND countif(month(local_date)=2 AND day(local_date)=29)=6178 AND sum(rain_fills)=(SELECT sum(filled) FROM audit)
 AND countif((hours_in_span=24 AND (precip_mm IS NULL OR max_hour_mm IS NULL OR max_hour_mm>precip_mm
 OR tmin_c IS NULL OR tmax_c IS NULL OR rhmin_pct IS NULL OR rhmax_pct IS NULL OR dew_c IS NULL OR solar_mj_m2 IS NULL OR wind_ms IS NULL))
 OR (hours_in_span<24 AND coalesce(tmin_c,tmax_c,rhmin_pct,rhmax_pct,dew_c,solar_mj_m2,wind_ms,precip_mm,max_hour_mm) IS NOT NULL))=0,
 'ok',error('daily integrity')) AS daily_check FROM daily;
SELECT IF(count(*)=(SELECT count(*) FROM rain_windows) AND countif(route>0)>0 AND countif(route<0)>0 AND
 sum(missing_hours) FILTER(route>0)=(SELECT sum(controlled) FROM audit) AND max(abs(precip_mm-after_mm))<1e-7
 AND bool_and(hours_in_span=24 AND rain_fills=missing_hours AND clock_level=0
 AND CASE WHEN route>0 THEN abs(precip_mm-reported_mm)<1e-7 ELSE abs(precip_mm-before_mm)<1e-7 END),
 'ok',error('daily mass')) AS controls FROM rain_windows r JOIN stations s USING(station)
 JOIN daily d ON r.station=d.station AND r.utc_start+offset_hours*interval 1 hour=d.local_date;
SELECT IF(count(*)=12924 AND count(DISTINCT(station,month))=12924 AND sum(days)=8895961
 AND sum(wet_antecedents+dry_antecedents)=8895961-1077 AND count(mx30_mm_h)=12924 AND count(rhmin_pct)=12924
 AND count(rhmax_pct)=12924 AND bool_and(complete_months>0 AND abs(mx30_mm_h-mx1_mm_h*mx30_factor)<1e-8
 AND tmin_c<=tmax_c AND rhmin_pct<=rhmax_pct AND daily_precip_mm>=0 AND solar_mj_m2>=0),
 'ok',error('monthly integrity')) AS profiles FROM monthly JOIN stations USING(station);
SELECT IF(count(*)=12924 AND max(abs(total-1))<1e-12 AND min(sectors)=17 AND sum(n)=213529709
 AND sum(measured)=161220270,'ok',error('wind sectors')) AS wind FROM
 (SELECT station,month,sum(samples) n,sum(frequency) total,sum(observed_hours) measured,count(*) AS sectors FROM wind_sectors GROUP BY ALL);
SELECT IF(count(*)=12924,'ok',error('baseline')) AS observed FROM monthly_change;
COPY (SELECT station,name,state,cohort,first_local,last_local,years_touched,whole_years_in_span,span_hours,joint_observed_hours,
 air_model,moisture_model,rain_model,wind_model,solar_model,climate_class,mx30_method,mx30_factor,observed AS raw_rain_hours,recovered,revised,
 replaced AS reviewed_rain_hours,filled AS rain_estimates,controlled,filled-controlled-shifted AS uncontrolled,shifted
 FROM stations JOIN audit USING(station) ORDER BY station) TO '../artifacts/coverage.csv' (HEADER);
COPY (SELECT rain_model,count(*) AS stations,sum(n) AS hours,sum(observed) AS raw_rain_hours,sum(recovered) AS recovered,sum(revised) AS revised,sum(replaced) AS replaced,
 sum(filled) AS estimated,sum(controlled) AS controlled,sum(shifted) AS shifted
 FROM stations JOIN audit USING(station) GROUP BY ALL ORDER BY 1) TO '../artifacts/summary.csv' (HEADER);
COPY (SELECT r.station,r.utc_start,r.local_date,r.precip_mm,r.rain_gap,r.rain_donors,
 w.reported_mm,w.missing_hours,w.route,w.before_mm
 FROM estimated_rain_extremes r LEFT JOIN rain_windows w ON r.station=w.station AND r.utc_start>=w.utc_start
 AND r.utc_start<w.utc_start+interval 24 hour ORDER BY r.precip_mm DESC,r.station,r.utc_start) TO '../artifacts/estimated-extremes.csv' (HEADER);
COPY (SELECT route,count(*) AS dates,sum(missing_hours) AS hours,count(distinct station) AS stations
 FROM rain_windows GROUP BY ALL ORDER BY 1) TO '../artifacts/routes.csv' (HEADER);
SELECT IF(count(*)=(SELECT count(*) FROM rain_blocks) AND bool_and(n=duration AND gaps>0 AND a=z
 AND abs(depth-applied_mm)<1e-7 AND hour(utc_start+duration*interval 1 hour)%duration=0),
 'ok',error('nested accumulation')) AS accumulation_check FROM (
 SELECT b.station,b.utc_start,b.duration,b.applied_mm,count(*) n,countif(h.rain_control=1) gaps,
 min(h.local_date) a,max(h.local_date) z,sum(h.precip_mm) depth
 FROM (SELECT *,utc_start+unnest(range(duration))*interval 1 hour AS slot FROM rain_blocks) b
 JOIN hourly h ON h.station=b.station AND h.utc_start=b.slot GROUP BY ALL);
COPY (SELECT duration,count(*) AS windows,countif(reported_mm<>applied_mm) AS adjusted,
 round(max(applied_mm-reported_mm),3) AS largest_adjustment_mm FROM rain_blocks GROUP BY duration ORDER BY 1)
 TO '../artifacts/blocks.csv' (HEADER);
COPY (SELECT * FROM rain_timing_review ORDER BY station,local_date) TO '../artifacts/timing.csv' (HEADER);
COPY (SELECT e.station,e.local_date,e.utc_start,round(e.precip_mm,3) prior_mm,
 round(h.precip_mm,3) revised_mm,h.rain_ingest,h.rain_gap,h.rain_control,
 round(d.max_hour_mm,3) revised_peak_mm,round(d.precip_mm,3) revised_total_mm,e.reported_mm,
 round(m.mx1_mm_h,3) revised_mx1,round(m.mx30_mm_h,3) revised_mx30
 FROM '../../20261230-ghcn-climate/artifacts/estimated-extremes.csv' e
 JOIN hourly h USING(station,utc_start,local_date) JOIN daily d USING(station,local_date)
 JOIN monthly m ON m.station=e.station AND m.month=month(e.local_date)
 ORDER BY e.station,e.utc_start) TO '../artifacts/storm-hours.csv' (HEADER);
SELECT IF(count(*)=13 AND countif(revised_mm<100)=11 AND countif(rain_ingest IN (1,2))=7,
 'ok',error('audited hours')) AS storm_check FROM '../artifacts/storm-hours.csv';
SELECT IF(count(*)=1 AND max(precip_mm)=144.3 AND max(rain_ingest)=2,'ok',error('Pensacola'))
 FROM hourly WHERE station='USW00013899' AND utc_start='2014-04-30 02:00';
