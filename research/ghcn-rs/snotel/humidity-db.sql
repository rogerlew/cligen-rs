.bail on
SET threads=2;
SET memory_limit='1450MB';
CREATE TABLE metadata AS SELECT 'SNOTEL-moisture-development-v1' AS archive,'S8' AS air,
 'R5' AS interior,'R6' AS sensorless,'1980-01-01 00 local standard' AS epoch,
 'percent' AS rh_units,'degC' AS temperature_units,'kPa' AS pressure_units,
 'NRCS AWDB, Copernicus ERA5 via Open-Meteo, Oregon State University PRISM AN91d' AS sources;
CREATE TABLE routes AS FROM (VALUES (1,'observed instantaneous RHUM'),(2,'observed preceding-hour mean RHUMV'),
 (3,'derived from observed DPTP'),(5,'R5 inside RH record'),(6,'R6 no local RH record'),
 (7,'R6 fallback on flagged S8 air')) m(route,meaning);
CREATE TABLE flag_bits AS FROM (VALUES (1,'S8 reconstructed air'),(2,'RH unobserved'),(4,'dew point unobserved'),
 (8,'no DPTP record'),(16,'derived companion'),(32,'observed inconsistency'),(64,'observed zero RH')) f(mask,meaning);
CREATE TABLE stations AS SELECT *,coalesce(rh_first,first_t) AS start_h,coalesce(rh_stop,stop_t) AS end_h,
 rh_first IS NULL AS sensorless FROM 'stations.parquet';
CREATE TABLE alternate_rhumv AS FROM 'alternate.parquet';
SELECT if(count(*)=2182,'pass',error('RHUMV overlap')) AS overlap_check FROM alternate_rhumv;
CREATE TABLE samples AS SELECT sid,t,temp,air_method::TINYINT AS air_method,review,rh,dew,vapor,vpd,
 route::TINYINT AS route,qr::TINYINT AS qr,qd::TINYINT AS qd,flags::TINYINT AS flags FROM 'filled/*.parquet';
CHECKPOINT;
CREATE VIEW hourly AS SELECT *,if(qr>0,rh,NULL) AS observed_rh,if(qd>0,dew,NULL) AS observed_dew FROM samples;
CREATE VIEW station_hours AS SELECT s.id,TIMESTAMP '1980-01-01'+t*INTERVAL 1 HOUR AS local_time,s.sensorless,h.*
 FROM hourly h JOIN stations s USING(sid);
CREATE VIEW reconstructed AS FROM station_hours WHERE NOT sensorless;
CREATE VIEW sensorless AS FROM station_hours WHERE sensorless;
CREATE VIEW station_days AS SELECT id,DATE '1980-01-01'+t//24 AS local_date,sensorless,
 min(rh) AS rh_min,max(rh) AS rh_max,avg(dew) AS dew_mean,avg(vpd) AS vpd_mean,
 countif(qr>0) AS rh_observed,countif(qd>0) AS dew_observed,countif((flags&96)>0 OR review) AS review_hours
 FROM station_hours GROUP BY id,t//24,sensorless HAVING count(*)=24;
WITH per_site AS (SELECT sid,count(*) AS n,count(DISTINCT t) AS u,min(t) AS a,max(t)+1 AS b,
 countif(route=6) AS external FROM samples GROUP BY sid)
SELECT if(count(*)=534 AND sum(n)=71843960 AND countif(n<>u OR n<>end_h-start_h OR a<>start_h OR b<>end_h
 OR a<first_t OR b>stop_t OR external<>if(sensorless,n,0))=0,'pass',error('station span')) AS spans
 FROM per_site JOIN stations USING(sid);
SELECT if(count(observed_rh)=4302057 AND count(observed_dew)=61325 AND countif(
 temp+rh+dew+vapor+vpd+flags IS NULL OR NOT isfinite(temp+rh+dew+vapor+vpd) OR rh NOT BETWEEN 0 AND 100
 OR vpd<0 OR vapor<=0 OR (dew>temp AND (qd=0 OR (flags&32)=0))
 OR ((flags&64)>0)<>(rh=0) OR ((flags&1)>0)<>(air_method>0)
 OR (route=7)<>(review AND route IN (5,7))
 OR (route IN (1,2))<>(qr>0) OR ((flags&2)>0)<>(qr=0) OR ((flags&4)>0)<>(qd=0)
 OR (route=3)<>(qr=0 AND qd>0))=0,'pass',error('moisture closure')) AS coverage FROM hourly;
-- Compare original support and every retained value, grade and sensor code.
WITH orig AS (SELECT sid::INTEGER AS sid,t,rh,dew,qr,qd,source FROM 'source/*/*.parquet'),
 kept AS (SELECT sid,t,observed_rh AS rh,observed_dew AS dew,qr,qd,if(qr>0,route,0) AS source
 FROM hourly WHERE qr>0 OR qd>0)
SELECT if(count(*)=0,'pass',error('changed station observation')) AS preserved FROM
 (FROM orig EXCEPT ALL FROM kept);
COPY (SELECT route,count(*) AS hours,count(DISTINCT sid) AS sites,countif(qd>0) AS dew_observed,
 countif((flags&32)>0) AS conflicts,countif((flags&64)>0) AS zero_rh,
 countif(review) AS air_review,round(min(dew),3) AS min_dew,round(max(dew),3) AS max_dew,
 round(max(vpd),3) AS max_vpd FROM samples GROUP BY route ORDER BY route)
 TO 'reports/archive.csv' (HEADER);
CHECKPOINT;
