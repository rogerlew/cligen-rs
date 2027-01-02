.bail on
SET threads=2;
SET memory_limit='1250MB';
CREATE TABLE metadata AS SELECT 'SNOTEL-solar-development-v1' AS archive,'S8' AS calendar,
 '1980-01-01 00 local standard' AS epoch,'hour beginning' AS label,'W/m2' AS flux_units,
 'MJ/m2' AS energy_units,'NRCS AWDB SRADV::1, Copernicus ERA5 via Open-Meteo' AS sources,interior,external
 FROM read_csv('reports/policy.txt',header=false,delim=' ',columns={interior:'INT',external:'INT'});
ALTER TABLE metadata ADD COLUMN solar_clock VARCHAR DEFAULT 'AWDB periodRef END, provisional, test +1h before integration';
CREATE TABLE methods AS FROM (VALUES (0,'ERA5 shortwave'),(1,'local analogs'),(2,'local analogs and edges'),
 (3,'local analogs, edges and peers'),(4,'concurrent peers'),(5,'regional calibration and concurrent peers'),
 (6,'reported AWDB')) m(code,meaning);
CREATE TABLE review_reasons AS FROM (VALUES (1,'sum of reported hours exceeds 12 kWh/m2'),
 (2,'reading exceeds 1350 W/m2'),(4,'reading above 100 W/m2 with zero grid light'),
 (8,'complete zero day with grid envelope over 2.5 kWh/m2')) f(mask,reason);
CREATE TABLE stations AS SELECT *,coalesce(r_first,first_t) AS start_h,coalesce(r_stop,stop_t) AS end_h,
 if(r_first IS NULL,'modeled','measured') AS kind FROM 'stations.parquet';
WITH audit AS (SELECT sid,count(*) AS n,countif(t<>start_h+file_row_number OR t IS NULL
 OR split_part(parse_filename(filename),'.',1)::INT<>sid) AS wrong FROM
 read_parquet('filled/*.parquet',filename=true,file_row_number=true) JOIN stations USING(sid) GROUP BY sid)
 SELECT if(count(*)=534 AND sum(n)=72046842 AND countif(wrong>0 OR n<>end_h-start_h
 OR start_h<first_t OR end_h>stop_t)=0,'pass',error('solar axis')) AS calendar FROM audit JOIN stations USING(sid);
CREATE TABLE samples AS SELECT sid,t,watts,method::TINYINT AS method,q::TINYINT AS q,
 flags::TINYINT AS flags,daylight FROM 'filled/*.parquet';
CHECKPOINT;
CREATE VIEW station_hours AS SELECT s.id,s.kind,TIMESTAMP '1980-01-01'+t*INTERVAL 1 HOUR AS local_time,
 h.*,if(q>0,watts,NULL) AS observed_wm2,watts*0.0036 AS energy_mj_m2 FROM samples h JOIN stations s USING(sid);
CREATE VIEW reconstructed AS FROM station_hours WHERE kind='measured';
CREATE VIEW modeled AS FROM station_hours WHERE kind='modeled';
CREATE VIEW station_days AS SELECT id,kind,local_time::DATE AS local_date,sum(energy_mj_m2) AS energy_mj_m2,
 countif(q>0) AS reported_hours,countif(q=3) AS verified_hours,bit_or(flags) AS flags
 FROM station_hours GROUP BY 1,2,3 HAVING count(*)=24;
SELECT if(count(*)=72046842 AND countif(q>0)=3009695 AND countif(q=0 AND kind='measured')=555564
 AND countif(watts IS NULL OR watts NOT BETWEEN 0 AND 1500 OR method IS NULL OR q IS NULL
 OR q NOT BETWEEN 0 AND 3 OR flags IS NULL OR flags NOT BETWEEN 0 AND 15 OR daylight IS NULL
 OR (NOT daylight AND q=0 AND watts<>0) OR (kind='modeled' AND (q<>0 OR flags<>0))
 OR method<>CASE WHEN q>0 THEN 6 WHEN kind='modeled' THEN external ELSE interior END)=0,
 'pass',error('solar coverage')) AS coverage FROM station_hours CROSS JOIN metadata;
WITH orig AS (SELECT sid::INT AS sid,t,watts,q FROM 'source/*/*.parquet'),
 kept AS (SELECT sid,t,watts,q FROM samples WHERE q>0)
 SELECT if(count(*)=0,'pass',error('solar observation changed')) AS preserved FROM (FROM orig EXCEPT ALL FROM kept);
COPY (SELECT kind,method,count(DISTINCT sid) AS sites,count(*) AS hours,countif(daylight) AS daylight_hours,
 countif(flags>0) AS review_hours,round(avg(watts),5) AS mean_wm2,round(max(watts),5) AS max_wm2
 FROM station_hours GROUP BY ALL ORDER BY 1,2) TO 'reports/archive.csv' (HEADER);
COPY (SELECT kind,count(*) AS days,count(DISTINCT id) AS sites,countif(reported_hours=24) AS reported_days,
 countif(flags>0) AS flagged_days,round(avg(energy_mj_m2),5) AS mean_mj,round(max(energy_mj_m2),5) AS max_mj
 FROM station_days GROUP BY 1 ORDER BY 1) TO 'reports/energy.csv' (HEADER);
COPY (WITH d AS (SELECT id,local_time::DATE AS dt,max(flags) AS f,countif(q>0) AS measured FROM reconstructed GROUP BY 1,2)
 SELECT id,count(*) AS days,countif(measured=24) AS complete,countif(f>0) AS flagged,countif(f&1>0) AS excessive_total,
 countif(f&2>0) AS high,countif(f&4>0) AS dark_spike,countif(f&8>0) AS zero_day FROM d GROUP BY id ORDER BY 1)
 TO 'reports/review.csv' (HEADER);
CHECKPOINT;
-- Method 5 describes the selected policy. With no candidate neighbor it reduces to ERA5.
CREATE TABLE spatial_support AS WITH distance AS (SELECT s.sid,d.sid AS donor,
 12742*asin(sqrt(least(1,(sin(radians(s.lat-d.lat)/2))^2
 +cos(radians(s.lat))*cos(radians(d.lat))*(sin(radians(s.lon-d.lon)/2))^2))) AS km
 FROM stations s CROSS JOIN stations d WHERE d.kind='measured' AND s.cell<>d.cell AND s.sid<>d.sid)
 SELECT s.sid,s.id,s.kind,least(8,count(donor)) AS potential_peers
 FROM stations s LEFT JOIN distance d ON d.sid=s.sid AND km BETWEEN 25 AND 500 GROUP BY ALL;
SELECT if(count(*)=534 AND countif(kind='modeled' AND potential_peers=0)=100,
 'pass',error('solar spatial support')) AS coverage FROM spatial_support;
CHECKPOINT;
