.bail on
SET threads=4;
CREATE TEMP VIEW station_hours AS FROM hourly WHERE station='2170:NV:SNTL';
SELECT if((SELECT schema_id FROM identity)='snotel-climate-v2' AND count(*)=96432 AND
 min(t)=306816 AND max(t)=403247 AND count(DISTINCT t)=96432 AND count(obs_precip_mm)=85269
 AND countif(strftime(local_date,'%m-%d')='02-29')=72 AND
 countif(t<>date_diff('hour',timestamp '1980-01-01',utc_start)-8 OR local_date<>date '1980-01-01'+t//24)=0,
 'pass',error('station calendar')) AS calendar FROM station_hours;
CREATE TEMP TABLE requests AS SELECT 'base/parquet/'||duration||'/'||job||'.parquet' AS path,parquet_sha256
 FROM sources WHERE station='2170:NV:SNTL' AND contains(request,'PRCP::1') AND duration IN ('HOURLY','DAILY');
COPY (SELECT parquet_sha256||'  '||path FROM requests ORDER BY path) TO 'awdb.sha256' (HEADER false);
SET VARIABLE files=(SELECT list(path ORDER BY path) FROM requests);
CREATE TEMP TABLE raw AS SELECT period-87648 AS t,element,value*25.4 AS mm,
 CASE qc WHEN 'V' THEN 3 WHEN 'C' THEN 2 WHEN 'E' THEN 1 END AS grade,contains(filename,'/HOURLY/') AS hourly_label
 FROM read_parquet(getvariable('files'),filename=true)
 WHERE element IN ('PRCP::1','PRCP::2') AND qc IN ('V','C','E') AND isfinite(value)
 AND value BETWEEN 0 AND if(contains(filename,'/HOURLY/'),6,10) AND period-87648 BETWEEN 306816 AND 403248;
SELECT if(count(*)=count(DISTINCT (t,element,hourly_label)) AND countif(hourly_label AND element='PRCP::1' AND t<403248)=85270
 AND countif(hourly_label AND t=306816 AND mm=0)=1 AND countif(NOT hourly_label AND t%24<>0)=0,'pass',error('source rows')) AS source FROM raw;
CREATE TEMP TABLE direct AS FROM raw WHERE hourly_label AND element='PRCP::1';
SELECT if(countif(obs_precip_mm IS DISTINCT FROM mm OR rain_grade<>coalesce(grade,0))=0,
 'pass',error('prior direct lineage')) AS old_clock FROM station_hours h LEFT JOIN direct a ON h.t+1=a.t;
CREATE TEMP TABLE days AS WITH gauges AS (SELECT date '1980-01-01'+t//24 AS local_date,
 max(mm) FILTER(element='PRCP::1') p1,max(grade) FILTER(element='PRCP::1') q1,
 max(mm) FILTER(element='PRCP::2') p2,max(grade) FILTER(element='PRCP::2') q2
 FROM raw WHERE NOT hourly_label GROUP BY 1)
 SELECT d.local_date,p1,q1,p2,q2,reported_precip_mm,precip_grade,d.precip_mm AS prior_mm
 FROM daily_controls d LEFT JOIN gauges USING(local_date) WHERE station='2170:NV:SNTL';
SELECT if(count(*)=4018 AND count(p1)=4016 AND countif(abs(p1-prior_mm)>1e-7)=997 AND
 countif(p1 IS DISTINCT FROM reported_precip_mm OR coalesce(q1,0)<>precip_grade)=0,'pass',error('control lineage')) AS controls FROM days;
COPY (WITH shifted AS (SELECT k,date '1980-01-01'+((t+k)//24)::INT AS local_date,sum(mm) x FROM direct
 CROSS JOIN range(-4,3) r(k) WHERE t+k BETWEEN 306816 AND 403247 GROUP BY 1,2 HAVING count(*)=24)
 SELECT k AS shift_from_label,count(*) complete,count(p1) primary_days,countif(abs(p1-x)<1e-7) primary_equal,
 count(p2) secondary_days,countif(abs(p2-x)<1e-7) secondary_equal,
 countif(p2>0) secondary_wet,countif(p2>0 AND abs(p2-x)<1e-7) wet_equal,
 round(avg(abs(p1-x)),6) primary_mae_mm,round(avg(abs(p2-x)),6) secondary_mae_mm
 FROM shifted JOIN days USING(local_date) GROUP BY k ORDER BY k) TO 'clock.csv' (HEADER);
-- P8 uses the PRISM day ending at 12 UTC. ERA5 is indexed by UTC interval start.
CREATE TEMP TABLE labels AS SELECT d,mm FROM (FROM 'history.parquet' UNION ALL FROM 'recent.parquet' WHERE d>date '2022-01-01')
 WHERE id='2170:NV:SNTL' AND lat=39.46544 AND lon=-117.62069;
SELECT if(count(*)=10958 AND count(DISTINCT d)=10958 AND min(d)=date '1996-01-01' AND max(d)=date '2025-12-31'
 AND countif(mm<0 OR mm IS NULL)=0,'pass',error('PRISM calendar')) AS grid FROM labels;
CREATE TEMP TABLE weights AS WITH grid AS
 (SELECT file_row_number::INT+140256 AS u,precipitation::DOUBLE AS e,date '1980-01-01'+(u+12)//24 AS d
 FROM read_parquet('era.parquet',file_row_number=true)),
 windows AS (SELECT *,sum(e) OVER(PARTITION BY d) mass,count(*) OVER(PARTITION BY d) n FROM grid)
 SELECT u-8 AS t,e,if(n=24,if(mass>0,mm*e/mass,mm/24),NULL) AS weight FROM windows LEFT JOIN labels USING(d);
COPY (SELECT h.t,d.mm AS direct,coalesce(d.grade,0) AS grade,p1,p2,h.precip_mm AS old_mm,h.rain_method::INT AS old_method,
 h.rain_flags::INT AS old_flags,if(h.gauge_grade>=2,h.obs_gauge_mm,NULL) AS gauge,e,weight,
 strftime(h.local_date,'%m-%d')='09-30' AS reset FROM station_hours h LEFT JOIN direct d USING(t)
 JOIN days USING(local_date) JOIN weights USING(t) ORDER BY h.t) TO 'input.parquet' (COMPRESSION zstd);
COPY (FROM days ORDER BY local_date) TO 'days.parquet';
