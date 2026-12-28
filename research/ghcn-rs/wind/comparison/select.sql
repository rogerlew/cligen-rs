CREATE TEMP TABLE sites AS FROM 'all.csv';
CREATE TEMP MACRO dayof(hr,zoneoffset) AS (TIMESTAMP '1980-01-01' + (hr+zoneoffset)*INTERVAL '1 hour')::DATE;
-- Daily scalar mean speed and bearing of the speed-weighted resultant.
CREATE TEMP MACRO bearingof(x,y) AS (degrees(atan2(-x,-y))+360)%360;
CREATE TEMP TABLE visible AS
 SELECT station,dayof(hr,offset_hours) AS date,avg(speed) s,
 bearingof(avg(-speed*sin(radians(bearing))),avg(-speed*cos(radians(bearing)))) d,
 sqrt(avg(-speed*sin(radians(bearing)))^2+avg(-speed*cos(radians(bearing)))^2) strength
 FROM '@G@/fixture/inputs/training.parquet' JOIN sites USING(station) GROUP BY ALL HAVING count(*)=24;
CREATE TEMP TABLE cases AS
 WITH pred AS (SELECT parse_filename(filename,true) station,hr,W5G_s s,W5G_d d
 FROM read_parquet('@G@/pred/*.parquet',filename=true)),
 daily AS (
 SELECT station,dayof(hr,offset_hours) AS date,avg(speed) obs,
 avg(-speed*sin(radians(bearing))) ox,avg(-speed*cos(radians(bearing))) oy,
 avg(s) candidate, avg(if(s=0,0,-s*sin(radians(d)))) px,avg(if(s=0,0,-s*cos(radians(d)))) py,
 countif(s>0 AND d IS NULL) unknown
 FROM truth JOIN pred USING(station,hr) JOIN sites USING(station)
 GROUP BY station,date HAVING count(*)=24 AND count(distinct hr)=24)
 SELECT *,bearingof(ox,oy) od,bearingof(px,py) pd, sqrt(ox^2+oy^2) os, sqrt(px^2+py^2) ps
 FROM daily WHERE date BETWEEN '2019-01-01' AND '2021-12-31';
SELECT count(*) n,count(distinct station) sites,countif(unknown>0) no_dir,countif(os<0.1) weak,
 countif(ps<0.1) weak_pred,min(date),max(date) FROM cases;
SELECT count(*) sites,min(k) min_visible,max(k) max_visible FROM
 (SELECT station,count(*) k FROM visible WHERE strength>=0.1 GROUP BY station);
SELECT count(*) overlap_count FROM visible JOIN cases USING(station,date);
COPY (SELECT * FROM cases ORDER BY station,date) TO 'candidates.parquet' (FORMAT PARQUET);
COPY (SELECT * FROM visible ORDER BY station,date) TO 'visible.parquet' (FORMAT PARQUET);
COPY (SELECT * FROM sites WHERE station IN (SELECT station FROM cases) ORDER BY station) TO 'panel.csv' (HEADER);
