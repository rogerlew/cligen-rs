.bail on
SET threads=8;
SET memory_limit='10GB';
SELECT if(count(*)=111898266 AND count(obs_temp_c)=110861179 AND count(obs_precip_mm)=85269 AND
 count(obs_solar_j_m2)=4368099 AND count(obs_wind_ms)=10199585 AND count(obs_rh_pct)=6110322 AND
 count(obs_dew_c)=85269 AND count(startup_prior)=1 AND
 countif(precip_mm+temp_c+dew_c+rh_pct+wind_ms+solar_j_m2+vapor_kpa+vpd_kpa IS NULL
 OR NOT isfinite(precip_mm+temp_c+dew_c+rh_pct+wind_ms+solar_j_m2+vapor_kpa+vpd_kpa)
 OR rh_pct NOT BETWEEN 0 AND 100 OR temp_c NOT BETWEEN -65 AND 60 OR vapor_kpa<=0 OR vpd_kpa<0
 OR (dew_c>temp_c AND (dew_grade=0 OR thermo_flags&32=0)) OR precip_mm<0 OR wind_ms<0
 OR (wind_ms=0)<>(wind_deg IS NULL) OR wind_deg NOT BETWEEN 0 AND 360
 OR solar_j_m2 NOT BETWEEN 0 AND 5400000 OR (solar_grade>0)<>(solar_source IS NOT NULL)
 OR fill_mask&outside_mask<>0 OR ((fill_mask|outside_mask)&1=0)<>(temp_grade>0)
 OR ((fill_mask|outside_mask)&2=0)<>(rh_grade>0) OR ((fill_mask|outside_mask)&4=0)<>(dew_grade>0)
 OR ((fill_mask|outside_mask)&8=0)<>(rain_grade>0) OR ((fill_mask|outside_mask)&16=0)<>wind_observed
 OR ((fill_mask|outside_mask)&32=0)<>(solar_grade>0)
 OR (rain_flags&3<>0 AND strftime(local_date,'%m-%d')='09-30'))=0,'pass',error('hourly values or provenance')) AS physical FROM hourly;
-- A physical row number check covers duplicates, holes, off-by-one shifts and station ordering.
WITH expected AS (SELECT *,sum(span_hours) OVER(ORDER BY sid)-span_hours AS prior FROM stations)
SELECT if(count(*)=111898266 AND countif(h.rowid<>prior+t-first_t OR t<first_t OR t>=stop_t
 OR utc_start<>timestamp '1980-01-01'+(t-offset_hours)*interval 1 hour
 OR local_date<>date '1980-01-01'+(t//24))=0,'pass',error('axis')) AS calendar FROM hourly h JOIN expected USING(sid,station);
-- Reconcile every reported value and grade against the unmasked projection by station and hour.
CREATE TEMP TABLE projected AS WITH
 a AS (SELECT split_part(parse_filename(filename),'.',1)::INT sid,bit_xor(hash(t,temp,qc)) air
 FROM read_parquet('observed/*.parquet',filename=true) WHERE temp IS NOT NULL GROUP BY 1),
 p AS (SELECT split_part(parse_filename(filename),'.',1)::INT sid,t,gauge,qg,direct,qp FROM read_parquet('precip/*.parquet',filename=true)),
 b AS (SELECT sid,bit_xor(hash(t,gauge,qg,direct,qp)) rain FROM p JOIN stations USING(sid) WHERE t>=first_t AND t<stop_t GROUP BY 1),
 c AS (SELECT sid,bit_xor(hash(t,coalesce(instant,mean_rh),if(qi>0,qi,qm),(dew_f-32)*5/9,qt,mph*0.44704,qs,bearing,qd,
 coalesce(sradv,swinv)*3600.,greatest(qa,qb))) aux FROM 'aux/*.parquet' JOIN stations USING(sid) WHERE t>=first_t AND t<stop_t GROUP BY 1)
SELECT * FROM a JOIN b USING(sid) LEFT JOIN c USING(sid);
WITH archived AS (SELECT sid,bit_xor(hash(t,obs_temp_c,temp_grade::INT)) FILTER(temp_grade>0) air,
 bit_xor(hash(t,obs_gauge_mm,gauge_grade::INT,obs_precip_mm,rain_grade::INT)) rain,
 bit_xor(hash(t,obs_rh_pct,rh_grade::INT,obs_dew_c,dew_grade::INT,obs_wind_ms,speed_grade::INT,obs_wind_deg,bearing_grade::INT,obs_solar_j_m2,solar_grade::INT))
 FILTER(rh_grade+dew_grade+speed_grade+bearing_grade+solar_grade>0) aux FROM hourly GROUP BY 1)
SELECT if(count(*)=652 AND countif(x.air IS DISTINCT FROM y.air OR x.rain IS DISTINCT FROM y.rain OR x.aux IS DISTINCT FROM y.aux)=0,
 'pass',error('source values or grades')) AS observations FROM archived x FULL JOIN projected y USING(sid);
CREATE TEMP TABLE rebuilt AS SELECT station,local_date,count(*) n,min(temp_c) lo,max(temp_c) hi,min(rh_pct) rhlo,max(rh_pct) rhhi,
 sum(precip_mm) rain,max(precip_mm) peak,sum(solar_j_m2)/1e6 solar,avg(dew_c) dew,avg(wind_ms) speed,
 bool_or(rain_flags&8<>0) conflict,count(obs_precip_mm) direct FROM hourly GROUP BY 1,2;
SELECT if(countif(n=24)=4662393 AND countif(n<>24)=77 AND countif(hours_in_span IS DISTINCT FROM n OR
 (n=24 AND (tmin_c+tmax_c+rhmin_pct+rhmax_pct+precip_mm+solar_mj_m2+wind_ms+dew_c+max_hour_mm IS NULL OR
 tmin_c<>lo OR tmax_c<>hi OR rhmin_pct<>rhlo OR rhmax_pct<>rhhi OR max_hour_mm<>peak OR abs(precip_mm-rain)>1e-7
 OR abs(solar_mj_m2-solar)>1e-9 OR abs(dew_c-dew)>1e-9 OR abs(wind_ms-speed)>1e-9))
 OR (n<24 AND coalesce(tmin_c,tmax_c,rhmin_pct,rhmax_pct,precip_mm,solar_mj_m2,wind_ms,dew_c,max_hour_mm) IS NOT NULL))=0,
 'pass',error('daily aggregation')) AS daily_check FROM daily FULL JOIN rebuilt USING(station,local_date);
SELECT if(countif(conflict)=998 AND countif(pulse_rejected)=1 AND countif(n=24 AND NOT pulse_rejected AND
 abs(rain-precip_mm)>1e-7 AND NOT(conflict AND direct>0))=0,'pass',error('rain budget')) AS totals FROM rebuilt JOIN controls USING(station,local_date);
WITH m AS (SELECT station,month(local_date) AS month,year(local_date),max(peak) peak FROM rebuilt WHERE n=24
 GROUP BY station,month(local_date),year(local_date),day(last_day(local_date)) HAVING count(*)=day(last_day(local_date))),
 b AS (SELECT station,month,count(*) k,avg(peak) rate FROM m GROUP BY 1,2)
SELECT if(count(*)=7824 AND count(mx30_mm_h)=513*12 AND countif(k IS DISTINCT FROM complete_months OR
 abs(rate-mx1_mm_h)>1e-9 OR abs(rate*fullhart_factor-mx30_mm_h)>1e-9)=0,'pass',error('monthly peaks')) AS peaks
 FROM monthly JOIN stations USING(station) JOIN b USING(station,month);
SELECT if(count(*)=7824 AND max(abs(f-1))<1e-10 AND min(k)=17 AND max(k)=17,'pass',error('wind sectors')) AS sectors
 FROM (SELECT station,month,count(*) k,sum(frequency) f FROM wind_sectors GROUP BY 1,2);
