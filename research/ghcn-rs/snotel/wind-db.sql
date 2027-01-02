.bail on
SET threads=2;
SET memory_limit='1300MB';
CREATE TABLE metadata AS SELECT 'SNOTEL-wind-development-v1' AS archive,'S8' AS calendar,
 '1980-01-01 00 local standard' AS epoch,'hour beginning' AS label,'m/s' AS speed_units,
 'meteorological from degrees' AS direction_units,'unknown' AS observed_height,
 'NRCS AWDB, Copernicus ERA5 10 m via Open-Meteo' AS sources,
 interior,external,direction_only FROM read_csv('reports/policy.txt',delim=' ',header=false,
 columns={interior:'INT',external:'INT',direction_only:'INT'});
CREATE TABLE methods AS FROM (VALUES (0,'ERA5 midpoint vector'),(1,'local regression'),
 (2,'local regression and endpoints for paired sites, circular bridge for direction-only sites'),
 (3,'local regression, peers and endpoints'),(4,'ERA5 plus regional departures'),
 (5,'retained AWDB reading')) m(code,meaning);
CREATE TABLE stations AS SELECT *,coalesce(least(s_first,d_first),first_t) AS start_h,
 coalesce(greatest(s_stop,d_stop),stop_t) AS end_h,
 CASE WHEN d_first IS NULL THEN 'modeled' WHEN s_first IS NULL THEN 'direction_only' ELSE 'paired' END AS kind
 FROM 'stations.parquet';
-- Each output file must enumerate exactly its own contiguous interval.
WITH audit AS (SELECT sid,count(*) AS n,countif(t<>start_h+file_row_number OR t IS NULL OR
 split_part(parse_filename(filename),'.',1)::INT<>sid) AS wrong FROM
 read_parquet('filled/*.parquet',filename=true,file_row_number=true) JOIN stations USING(sid) GROUP BY sid)
 SELECT if(count(*)=534 AND sum(n)=70017322 AND countif(wrong>0 OR n<>end_h-start_h OR start_h<first_t OR end_h>stop_t)=0,
 'pass',error('wind axis')) AS calendar FROM audit JOIN stations USING(sid);
CREATE TABLE samples AS SELECT sid,t,speed,bearing,qs::TINYINT AS qs,qd::TINYINT AS qd FROM 'filled/*.parquet';
CHECKPOINT;
CREATE VIEW hourly AS SELECT *,if(qs>0,speed,NULL) AS observed_speed,if(qd>0,bearing,NULL) AS observed_bearing,
 if(speed>0,bearing%360,NULL) AS direction FROM samples;
CREATE VIEW station_hours AS SELECT s.id,s.kind,TIMESTAMP '1980-01-01'+t*INTERVAL 1 HOUR AS local_time,h.*,
 CASE WHEN qs>0 THEN 5 WHEN speed IS NULL THEN NULL WHEN s_first IS NULL THEN external ELSE interior END AS speed_method,
 CASE WHEN qd>0 THEN 5 WHEN bearing IS NULL THEN NULL WHEN kind='direction_only' THEN direction_only
 WHEN kind='modeled' THEN external ELSE interior END AS bearing_method,
 if(speed=0,0,-speed*sin(radians(h.direction))) AS u,if(speed=0,0,-speed*cos(radians(h.direction))) AS v
 FROM hourly h JOIN stations s USING(sid) CROSS JOIN metadata;
CREATE VIEW reconstructed AS FROM station_hours WHERE kind='paired';
CREATE VIEW direction_only AS FROM station_hours WHERE kind='direction_only';
CREATE VIEW sensorless AS FROM station_hours WHERE kind='modeled';
CREATE VIEW station_days AS SELECT id,kind,local_time::DATE AS local_date,avg(speed) AS mean_speed,
 max(speed) AS max_hourly_speed,avg(u) AS mean_u,avg(v) AS mean_v,countif(qs>0) AS measured_speed_hours,
 countif(qd>0) AS measured_bearing_hours FROM station_hours GROUP BY 1,2,3 HAVING count(*)=24 AND count(u)=24;
SELECT if(count(*)=70017322 AND count(observed_speed)=6803369 AND count(observed_bearing)=7800060
 AND countif(qs IS NULL OR qd IS NULL OR qs NOT BETWEEN 0 AND 3 OR qd NOT BETWEEN 0 AND 3
 OR (speed IS NOT NULL)<>(s_first IS NULL OR (t>=s_first AND t<s_stop))
 OR speed NOT BETWEEN 0 AND 65 OR bearing NOT BETWEEN 0 AND 360
 OR (bearing IS NOT NULL AND d_first IS NOT NULL AND (t<d_first OR t>=d_stop))
 OR (coalesce(speed,1)>0 AND (d_first IS NULL OR (t>=d_first AND t<d_stop)) AND bearing IS NULL)
 OR (speed=0 AND direction IS NOT NULL))=0,'pass',error('wind support')) AS coverage
 FROM hourly JOIN stations USING(sid);
WITH orig AS (SELECT sid::INT AS sid,t,speed,bearing,qs,qd FROM 'source/*/*.parquet'),
 kept AS (SELECT sid,t,observed_speed AS speed,observed_bearing AS bearing,qs,qd FROM hourly WHERE qs>0 OR qd>0)
SELECT if(count(*)=0,'pass',error('wind observation changed')) AS preserved FROM (FROM orig EXCEPT ALL FROM kept);
COPY (SELECT kind,count(DISTINCT sid) AS sites,count(*) AS hours,count(speed) AS speeds,countif(qs>0) AS measured_speed,
 countif(qd>0) AS measured_bearing,countif(qd=0 AND bearing IS NOT NULL) AS inferred_bearing,
 countif(speed=0) AS calm,countif(speed IS NULL OR (speed>0 AND direction IS NULL)) AS incomplete_vectors,
 round(avg(speed),5) AS mean_speed,round(max(speed),5) AS max_speed,round(max(if(qs=0,speed,NULL)),5) AS max_estimate
 FROM hourly JOIN stations USING(sid) GROUP BY 1 ORDER BY 1) TO 'reports/archive.csv' (HEADER);
COPY (SELECT kind,count(*) AS complete_days,count(DISTINCT id) AS sites FROM station_days GROUP BY kind ORDER BY 1)
 TO 'reports/days.csv' (HEADER);
CHECKPOINT;
