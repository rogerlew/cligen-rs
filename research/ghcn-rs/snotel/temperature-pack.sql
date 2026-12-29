.bail on
SET threads=2;
SET memory_limit='2GB';
CREATE TEMP TABLE linked AS SELECT s.id,s.Latitude AS lat,s.Longitude AS lon,o.d,o.tmin,o.tmax
 FROM 'batch-??.stage/prism/data.parquet' o JOIN 'sites.csv' s USING(Name)
 WHERE abs(o.lat-s.Latitude)<=0.000051 AND abs(o.lon-s.Longitude)<=0.000051;
WITH checks AS (SELECT id,count(*) AS n,count(DISTINCT d) AS dates,min(d) AS a,max(d) AS b,
 countif(month(d)=2 AND day(d)=29) AS leap,
 countif(tmin IS NULL OR tmax IS NULL OR NOT (tmin BETWEEN -100 AND 65 AND tmax BETWEEN -100 AND 65)) AS bad
 FROM linked GROUP BY id)
SELECT if(count(*)=508 AND (SELECT count(*) FROM 'batch-??.stage/prism/data.parquet')=508*9498
 AND countif(n<>9498 OR dates<>9498 OR a<>DATE '1996-01-01' OR b<>DATE '2022-01-01' OR leap<>7 OR bad<>0)=0,
 'pass',error('site, calendar, values or coordinates')) AS calendar FROM checks;
SET threads=1;
COPY (FROM linked ORDER BY id,d) TO 'thermal.tmp.parquet' (FORMAT parquet,compression zstd);
SELECT if(count(*)=0,'pass',error('Parquet mismatch')) AS packed FROM (
 FROM linked EXCEPT ALL FROM 'thermal.tmp.parquet');
