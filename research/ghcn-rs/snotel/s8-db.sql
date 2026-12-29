.bail on
SET threads=2;
SET memory_limit='1450MB';
CREATE TABLE metadata AS SELECT 'SNOTEL-temperature-development-v2' AS archive,'S8' AS candidate,
 'degC' AS units,'1980-01-01 00 local standard' AS epoch,'TOBS::1' AS element,
 'NRCS AWDB, Copernicus ERA5 via Open-Meteo, Oregon State University PRISM AN91d' AS sources;
CREATE TABLE methods AS FROM (VALUES (0,'observed'),(1,'bridge or ERA5 with available peers'),
 (2,'PRISM adjusted'),(3,'native daily adjustment'),(4,'large disagreement fallback'),
 (5,'screened estimated daily control')) AS m(method,meaning);
CREATE TEMP TABLE overlay AS SELECT sid,t,s7,s8,route FROM 'natural/pred/*.parquet'
 FULL JOIN 'natural/s8/*.parquet' USING(sid,t);
WITH gaps AS (SELECT sid,t,temp,review FROM 'filled/*.parquet' WHERE method>0),
 estimated AS (SELECT split_part(parse_filename(filename),'.',1)::INT AS sid,day
 FROM read_parquet('controls/*.parquet',filename=true) WHERE low<=high AND (ql=1 OR qh=1))
SELECT if(count(*)=714165 AND count(DISTINCT (gaps.sid,gaps.t))=714165 AND countif(temp IS NULL
 OR s7+s8+route IS NULL OR temp<>s7 OR NOT isfinite(s8) OR (route>0)<>(day IS NOT NULL)
 OR ((route<4 OR review) AND s8<>s7) OR abs(s8-s7)>10)=0,
 'pass',error('natural gap coverage')) AS checked FROM gaps FULL JOIN overlay USING(sid,t)
 LEFT JOIN estimated e ON e.sid=coalesce(gaps.sid,overlay.sid) AND e.day=coalesce(gaps.t,overlay.t)//24;
CREATE TABLE decisions AS SELECT * FROM overlay WHERE route>0;
COPY (SELECT route,count(*) AS hours,count(DISTINCT sid) AS sites,count(DISTINCT (sid,t//24)) AS dates,
 countif(s8<>s7) AS changed,countif(s8<>s7 AND (s8< -50 OR s8>45)) AS rare_changed,
 round(max(abs(s8-s7)),6) AS max_change,round(avg(abs(s8-s7)),6) AS mean_change
 FROM decisions GROUP BY 1 ORDER BY 1) TO 'reports/natural.csv' (HEADER);
CREATE TABLE samples AS SELECT sid,t,qc::TINYINT AS qc,coalesce(s8,temp) AS temp,
 if(s8 IS NULL,method,5)::TINYINT AS method,review
 FROM 'filled/*.parquet' LEFT JOIN (SELECT sid,t,s8 FROM decisions WHERE s8<>s7) USING(sid,t);
CREATE VIEW hourly AS SELECT sid,t,if(method=0,temp,NULL) AS observed,qc,temp,method,review FROM samples;
CHECKPOINT;
CREATE TABLE stations AS SELECT s.*,a.first_t,a.stop_t,a.filled_hours FROM 'stations.parquet' s
 JOIN (SELECT sid,min(t) AS first_t,max(t)+1 AS stop_t,countif(method>0) AS filled_hours
 FROM hourly GROUP BY sid) a USING(sid);
SELECT if(count(*)=534 AND sum(stop_t-first_t)=73567533 AND sum(filled_hours)=714165
 AND countif(first_t<lo OR stop_t>stop)=0,'pass',error('temperature support')) AS spans FROM stations;
SELECT if(count(*)=73567533 AND count(temp)=count(*) AND count(observed)=72853368 AND countif(
 NOT (temp BETWEEN -65 AND 60) OR (method=0)<>(observed IS NOT NULL) OR (method=0)<>(qc BETWEEN 1 AND 3)
 OR (observed IS NOT NULL AND observed<>temp))=0,
 'pass',error('gaps or changed observations')) AS coverage FROM hourly;
-- Check the restored observational signatures independently of the model.
WITH before AS (SELECT split_part(parse_filename(filename),'.',1)::INT AS sid,
 count(*) AS n,bit_xor(hash(t,temp,qc)) AS signature FROM read_parquet('observed/*.parquet',filename=true)
 WHERE temp IS NOT NULL GROUP BY 1),
after_fill AS (SELECT sid,count(*) AS n,bit_xor(hash(t,observed,qc::INT)) AS signature
 FROM hourly WHERE observed IS NOT NULL GROUP BY sid)
SELECT if(count(*)=534,'pass',error('source mismatch')) AS preserved FROM before JOIN after_fill USING(sid,n,signature);
CREATE TABLE daily AS SELECT sid,t//24 AS day,min(temp) AS tmin,max(temp) AS tmax,
 countif(review)::TINYINT AS review_hours,countif(method>0)::TINYINT AS filled_hours FROM hourly GROUP BY 1,2 HAVING count(*)=24;
CREATE VIEW station_hours AS SELECT id,TIMESTAMP '1980-01-01'+t*INTERVAL 1 HOUR AS local_time,
 observed,qc,temp,method,review FROM hourly JOIN stations USING(sid);
CREATE VIEW station_days AS SELECT id,DATE '1980-01-01'+day AS local_date,tmin,tmax,daily.review_hours,daily.filled_hours
 FROM daily JOIN stations USING(sid);
COPY (SELECT method,qc,count(*) AS hours,count(DISTINCT sid) AS sites,
 round(min(temp),4) AS coldest,round(max(temp),4) AS warmest,countif(temp< -50 OR temp>45) AS rare,countif(review) AS review_hours
 FROM hourly GROUP BY 1,2 ORDER BY 1,2) TO 'reports/reconstruction.csv' (HEADER);
COPY (SELECT filled_hours>0 AS reconstructed,count(*) AS days,count(DISTINCT sid) AS sites,
 sum(filled_hours) AS imputed_hours,countif(review_hours>0) AS review_days FROM daily GROUP BY 1 ORDER BY 1) TO 'reports/days.csv' (HEADER);
CHECKPOINT;
