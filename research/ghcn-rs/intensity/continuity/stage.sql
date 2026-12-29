.bail on
SET threads=1;
-- Check the 1980 national epoch against the I2 UTC development axis.
SELECT IF(date_diff('hour',timestamp '1980-01-01',timestamp '2019-01-01')=341880
 AND date_diff('hour',timestamp '1980-01-01',timestamp '2022-12-30')=376896
 AND timestamp '2019-01-01'+INTERVAL 10183 HOUR=timestamp '2020-02-29 07:00'
 AND timestamp '2019-01-01'+INTERVAL 35015 HOUR=timestamp '2022-12-29 23:00',
 'pass',error('calendar')) AS axis;
CREATE TABLE heavy AS
WITH src AS (SELECT parse_filename(filename,true) station,start_hour,depth
 FROM read_parquet('stage/hourly/*.parquet',filename=true)),
peaks AS (SELECT *,list_max(depth) h,list_position(depth,h) pos,
 start_hour+pos-1 AS p,depth[pos-1] AS l,depth[pos+1] AS r,
 ((substr(station,3)::BIGINT<<32)+start_hour)::UBIGINT AS key FROM src)
SELECT station,state,lat,lon,key,start_hour,depth,h,p,l,r,(p-if(l>=r,1,0))::INTEGER AS left_hour,
 peak_hour,peak_t,next_t,peak_td,next_td,peak_vpd,next_vpd,peak_p,next_p,km
FROM peaks JOIN 'stage/us.csv' USING(station) JOIN 'weather.parquet' USING(key)
WHERE h>1000;
SELECT IF(count(*)=3057 AND count(DISTINCT key)=3057 AND countif(peak_hour=p)=3057
 AND countif(l+r>0)=2761 AND min(left_hour)>=1 AND max(left_hour)+2<35016,
 'pass',error('heavy storm roster')) AS heavy FROM heavy;
COPY (SELECT * EXCLUDE(peak_hour) FROM heavy WHERE l+r>0 ORDER BY key)
 TO 'pairs.parquet' (FORMAT PARQUET);
COPY (SELECT DISTINCT station,state,lat,lon FROM 'stage/us.csv'
 WHERE station IN (SELECT parse_filename(filename,true) FROM read_parquet('stage/hourly/*.parquet',filename=true))
 ORDER BY station) TO 'sites.parquet' (FORMAT PARQUET);

-- Do not open answers, other roles or any subhourly channel.
CREATE TABLE locations AS
WITH c AS (SELECT * FROM read_csv('coords.txt',sep=' ',header=false,columns={'id':'varchar','x':'double','y':'double'})
 WHERE id NOT IN (SELECT 'USW000'||substr(station,3) FROM 'stage/us.csv')),
s AS (SELECT DISTINCT station,lat,lon FROM heavy WHERE l+r>0)
SELECT station,id,x,y,6371*acos(least(1,sin(radians(x))*sin(radians(lat))+
 cos(radians(x))*cos(radians(lat))*cos(radians(lon-y)))) km
 FROM s CROSS JOIN c WHERE km BETWEEN 2 AND 100;
-- Avoid negative DuckDB list subscripts for series starting after the epoch.
SET threads=4;
CREATE TABLE series AS
WITH raw AS (
 SELECT split_part(filename,'/',2) AS id,element,a,vals
 FROM read_parquet('dev/*/inputs.parquet',filename=true)
 WHERE element IN ('wind_speed','wind_direction','precipitation'))
SELECT id,element,greatest(0,a-341880) AS first_hour,
 vals[greatest(1,341880-a+1):376896-a] AS data
FROM raw SEMI JOIN locations USING(id) WHERE a<376896 AND a+len(vals)>341880;
SET threads=1;
SELECT IF(count(*)=count(DISTINCT (id,element)) AND bool_and(first_hour>=0 AND
 len(data)>0 AND first_hour+len(data)<=35016),'pass',error('series')) AS channels FROM series;
COPY (SELECT * FROM series ORDER BY id,element) TO 'series.parquet' (FORMAT PARQUET);
COPY (SELECT * FROM locations SEMI JOIN series USING(id) ORDER BY station,km,id)
 TO 'links.parquet' (FORMAT PARQUET);
