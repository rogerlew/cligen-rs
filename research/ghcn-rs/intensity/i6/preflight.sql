.bail on
SET threads=2;
CREATE TABLE queries AS WITH src AS (
 SELECT parse_filename(filename,true) station,split_part(filename,'/',3) AS panel,start_hour,depth
 FROM read_parquet(['../stage/spatial/*.parquet','../stage/temporal/*.parquet','../stage/external/*.parquet'],filename=true))
SELECT station,state,panel,start_hour,depth,lat,lon,
 ((if(panel='external',100000,0)+cast(substr(station,3) AS BIGINT))<<32)+start_hour AS key
 FROM src JOIN (SELECT * FROM '../stage/us.csv' UNION ALL SELECT * FROM '../stage/de.csv') USING(station);
CREATE TABLE donors AS WITH src AS (
 SELECT parse_filename(filename,true) station,start_hour,len(depth) n
 FROM read_parquet('../stage/hourly/*.parquet',filename=true))
SELECT station,state,start_hour,n,lat,lon,row_number() OVER(ORDER BY station,start_hour)-1 AS id
 FROM src JOIN '../stage/us.csv' USING(station);
SELECT IF(count(*)=56451 AND count(DISTINCT key)=56451 AND countif(panel='external')=22176
 AND countif(panel='temporal')=24490 AND countif(panel='spatial')=9785,
 'pass',error('keys')) AS inventory FROM queries;
WITH pairs AS (SELECT key,parse_dirname(filename) panel,unnest(donors) AS id
 FROM read_parquet('*/neighbors.parquet',filename=true))
SELECT IF(count(*)=56451*64 AND count(DISTINCT (key,id))=56451*64 AND countif(
 (d.start_hour+d.n+168<=q.start_hour OR q.start_hour+len(depth)+168<=d.start_hour)
 AND (q.panel='temporal' OR (q.state!=d.state AND 6371*acos(least(1,
 sin(radians(q.lat))*sin(radians(d.lat))+cos(radians(q.lat))*cos(radians(d.lat))*cos(radians(q.lon-d.lon))))>=150)))=56451*64,
 'pass',error('donor exclusions')) AS neighbors
FROM queries q JOIN pairs USING(key,panel) JOIN donors d USING(id);
WITH members AS (
 SELECT key,depth,first,len(depth)*12 AS n,summaries
 FROM (SELECT *,parse_dirname(filename) panel FROM read_parquet('*/draws.parquet',filename=true))
 JOIN queries USING(key,panel)
)
SELECT IF(count(*)=56451 AND count(DISTINCT key)=56451 AND
 countif(len(summaries)=2048 AND len(first)=2*n AND list_min(first)>=0 AND
 list_transform(range(2*len(depth)),lambda i:list_sum(first[i*12+1:i*12+12]))=
 list_transform(list_concat(depth,depth),lambda v:v*720))=56451,
 'pass',error('allocation')) AS first_members FROM members;
