SET threads=8;
CREATE TABLE sites AS SELECT * FROM 'sites.csv';
CREATE TABLE available AS SELECT * FROM 'parent.parquet';
SELECT if(count(*)=@VISIBLE@ AND count(DISTINCT station)=169
 AND count(DISTINCT (station,hr))=count(*) AND countif(speed=0)=@CALMS@
 AND countif(hr>=352056 AND hr<352080)=@LEAP@ AND min(hr)=341888 AND max(hr)=368191
 AND countif(speed<0 OR speed>=150 OR bearing NOT BETWEEN 0 AND 360 OR (bearing=0 AND speed>0))=0,
 'ok',error('parent inventory')) AS calendar FROM available;
SELECT if(count(*)=169 AND bool_and(lo=first_hr AND hi=last_hr),'ok',error('station bounds')) AS endpoints
 FROM (SELECT station,min(hr) lo,max(hr) hi FROM available GROUP BY station) JOIN sites USING(station);
CREATE TABLE blocks AS SELECT station,width,begin_hr,false AS fresh FROM 'blocks.csv';
CREATE TEMP VIEW years AS SELECT unnest([341888,350648,359432]) AS base,unnest([350648,359432,368192]) AS stop;
-- One candidate per interval of width+16 and a stable random phase.
-- First allocate the longest blocks. Smaller candidates must stay at
-- least eight hours from already allocated or previously masked blocks.
-- @WIDTHS@
CREATE TABLE mask AS SELECT station,begin_hr,width,fresh,unnest(range(begin_hr,begin_hr+width)) AS hr FROM blocks;
SELECT if(count(*)=count(distinct (station,hr)) AND countif(hr<=first_hr OR hr>=last_hr)=0
 AND countif(fresh)=169*3*(48+24*6+6*24+2*168+720),
 'ok',error('schedule overlap, count or support')) AS schedule FROM mask JOIN sites USING(station);
SELECT if(count(*)=0,'ok',error('prior gap leak')) AS previous
 FROM available JOIN mask USING(station,hr) WHERE NOT fresh;
CREATE TABLE truth AS SELECT station,hr,speed,bearing,width,begin_hr FROM available JOIN mask USING(station,hr) WHERE fresh;
COPY (SELECT * FROM available ANTI JOIN mask USING(station,hr) ORDER BY station,hr)
 TO 'fixture/inputs/training.parquet' (FORMAT PARQUET,COMPRESSION ZSTD);
SELECT if(count(*)=0,'ok',error('visible gap')) AS separation
 FROM 'fixture/inputs/training.parquet' JOIN mask USING(station,hr);
SELECT if(count(*)=169 AND bool_and(lo=first_hr AND hi=last_hr AND n>=720),'ok',error('insufficient training'))
 AS training FROM (SELECT station,min(hr) lo,max(hr) hi,count(*) n FROM 'fixture/inputs/training.parquet' GROUP BY station) JOIN sites USING(station);
COPY (SELECT station,width,begin_hr FROM blocks WHERE fresh ORDER BY station,begin_hr) TO 'schedule.csv' (HEADER);
COPY (WITH counts AS (SELECT b.station,b.width,b.begin_hr,count(t.hr) n,countif(t.speed=0) calm,
 countif(t.hr>=352056 AND t.hr<352080) leap_hours FROM blocks b LEFT JOIN truth t USING(station,width,begin_hr)
 WHERE fresh GROUP BY ALL)
 SELECT width,count(distinct station) sites,count(*) blocks,countif(n=0) empty_blocks,countif(n=width) full_blocks,
 sum(n) n,sum(calm) calm,sum(leap_hours) leap_hours FROM counts GROUP BY width ORDER BY width)
 TO 'coverage.csv' (HEADER);
