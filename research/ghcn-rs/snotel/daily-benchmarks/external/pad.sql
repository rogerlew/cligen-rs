.bail on
SET threads=1;
CREATE TABLE raw AS FROM '../visible.parquet';
CREATE TABLE expanded AS
WITH span AS (SELECT panel,id,utc_offset,lat,lon,elevation_m,
 date_trunc('year',min(local_day)) AS a,date_trunc('year',max(local_day))+interval 1 year AS b
 FROM raw GROUP BY ALL),
axis AS (SELECT * EXCLUDE(a,b),unnest(range(a,b,interval 1 day))::DATE local_day FROM span)
SELECT axis.*,raw.x,raw.y FROM axis LEFT JOIN raw USING(panel,id,local_day);
SELECT if(count(*)=count(DISTINCT(panel,id,local_day)) AND count(x)=(SELECT count(x) FROM raw)
 AND count(y)=(SELECT count(y) FROM raw) AND min(local_day)>='1996-01-01' AND max(local_day)<='2021-12-31'
 AND NOT EXISTS(FROM raw EXCEPT ALL SELECT panel,id,local_day,utc_offset,lat,lon,elevation_m,x,y FROM expanded),
 'pass',error('calendar padding')) FROM expanded;
COPY (FROM expanded ORDER BY panel,id,local_day) TO 'visible.parquet';
