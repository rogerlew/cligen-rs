.bail on
SET threads=3;
SET memory_limit='1900MB';
CREATE TABLE v AS FROM 'visible.parquet';
CREATE TABLE sites AS SELECT DISTINCT id,cell,utc_offset FROM v JOIN 'temperature/stations.parquet' USING(id,utc_offset);
CREATE TABLE cells AS SELECT DISTINCT cell,utc_offset FROM sites;
CREATE MACRO filecell(f) AS split_part(parse_filename(f),'.',1);
-- Convert all available cells to fixed local days before joining. Grid values
-- are a separate auxiliary source, never station observations.
CREATE MACRO days(i,z) AS floor((i+z)/24)::INT;
CREATE TABLE ta AS SELECT cell,utc_offset,days(i,utc_offset) AS d,min(temp) lo,max(temp) hi
 FROM (SELECT filecell(filename) cell,file_row_number AS i,temp FROM read_parquet('temperature/grid/*.parquet',filename=true,file_row_number=true))
 JOIN cells USING(cell) WHERE isfinite(temp) GROUP BY 1,2,3 HAVING count(*)=24;
CREATE TABLE moisture AS SELECT cell,utc_offset,days(i,utc_offset) AS d,avg(dew) td
 FROM (SELECT filecell(filename) cell,file_row_number AS i,dew FROM read_parquet('humidity/*.parquet',filename=true,file_row_number=true))
 JOIN cells USING(cell) WHERE isfinite(dew) GROUP BY 1,2,3 HAVING count(*)=24;
CREATE TABLE rain AS SELECT cell,utc_offset,days(i,utc_offset) AS d,sum(precipitation) mm
 FROM (SELECT filecell(filename) cell,file_row_number AS i,precipitation FROM read_parquet('rain/*.parquet',filename=true,file_row_number=true))
 JOIN cells USING(cell) WHERE isfinite(precipitation) AND precipitation>=0 GROUP BY 1,2,3 HAVING count(*)=24;
CREATE TABLE sun AS SELECT cell,utc_offset,days(i,utc_offset) AS d,sum(shortwave_radiation)*0.0036 mj
 FROM (SELECT filecell(filename) cell,file_row_number-1 AS i,shortwave_radiation FROM read_parquet('solar/grid/*.parquet',filename=true,file_row_number=true))
 JOIN cells USING(cell) WHERE isfinite(shortwave_radiation) AND shortwave_radiation>=0 GROUP BY 1,2,3 HAVING count(*)=24;
CREATE TABLE vectors AS SELECT cell,utc_offset,days(i,utc_offset) AS d,avg(sqrt(u*u+w*w)) ms,
 (degrees(atan2(-avg(u),-avg(w)))+360)%360 deg
 FROM (SELECT filecell(filename) cell,file_row_number AS i,(u::DOUBLE+lead(u) OVER win)/2 AS u,
 (v::DOUBLE+lead(v) OVER win)/2 AS w FROM read_parquet('wind/grid/*.parquet',filename=true,file_row_number=true)
 WINDOW win AS (PARTITION BY filename ORDER BY file_row_number)) JOIN cells USING(cell)
 WHERE isfinite(u+w) GROUP BY 1,2,3 HAVING count(*)=24;
SET threads=1;
CREATE TABLE inventory AS SELECT panel,id,printf('SN%09d',row_number() OVER(ORDER BY panel,id)) station,
 ntile(4) OVER(PARTITION BY panel ORDER BY count(x)/count(*),id) cohort,count(*) AS n,count(x) AS available
 FROM v GROUP BY 1,2;
CREATE TABLE bundle AS SELECT panel,id,station,cohort,local_day AS date,
 if(panel='temperature',x,lo) AS tmin_c, if(panel='temperature',y,hi) AS tmax_c,
 round(td,6) td_c,NULL::DOUBLE rh_pct,if(panel='solar',x,round(mj,6)) solar_mj,
 if(panel='wind',x,round(ms,6)) wind_ms, if(panel='wind',y,round(deg,6)) wind_deg,round(mm,6) rain_mm
 FROM (SELECT *,local_day-date '1996-01-01' AS d FROM v JOIN sites USING(id,utc_offset)) a
 JOIN inventory USING(panel,id) JOIN ta USING(cell,utc_offset,d) JOIN moisture USING(cell,utc_offset,d)
 JOIN sun USING(cell,utc_offset,d) JOIN rain USING(cell,utc_offset,d) JOIN vectors USING(cell,utc_offset,d);
SELECT if(count(*)=(SELECT count(*) FROM v) AND count(*)=count(DISTINCT(panel,id,date))
 AND countif((CASE WHEN panel='temperature' THEN tmin_c WHEN panel='wind' THEN wind_ms ELSE solar_mj END)
 IS DISTINCT FROM x OR (CASE WHEN panel='temperature' THEN tmax_c WHEN panel='wind' THEN wind_deg END)
 IS DISTINCT FROM y OR rh_pct IS NOT NULL OR NOT isfinite(td_c+rain_mm))=0,
 'pass',error('calendar or leakage')) AS coverage FROM bundle JOIN (SELECT *,local_day AS date FROM v) vv USING(panel,id,date);
COPY (SELECT * FROM inventory ORDER BY station) TO 'inventory.csv';
COPY (SELECT DISTINCT station,lat,lon,elevation_m,utc_offset AS offset_hours FROM inventory JOIN v USING(panel,id)
 ORDER BY station) TO 'sites.csv';
COPY (SELECT station,date,tmin_c,tmax_c,td_c,rh_pct,solar_mj,wind_ms,wind_deg,rain_mm FROM bundle ORDER BY station,date)
 TO 'weather.csv';
COPY (WITH span AS (SELECT panel,id,min(local_day) a,max(local_day) b FROM v GROUP BY 1,2)
 SELECT i.* REPLACE (cohort+if(month(a)=1 AND day(a)=1 AND month(b)=12 AND day(b)=31,0,4) AS cohort)
 FROM inventory i JOIN span USING(panel,id) ORDER BY station) TO 'groups.csv';
