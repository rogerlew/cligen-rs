.bail on
SET threads=2;
SET memory_limit='1500MB';
SELECT if(count(*)=508 AND countif(a.tmin<>b.tmin OR a.tmax<>b.tmax)=0,
 'pass',error('PRISM overlap')) AS seam FROM 'history.parquet' a
 JOIN 'extensions/time/thermal.parquet' b USING(id,d,lat,lon);
SET threads=1;
COPY (SELECT * FROM (
 FROM 'history.parquet' UNION ALL
 FROM 'extensions/time/thermal.parquet' WHERE d>DATE '2022-01-01' UNION ALL
 FROM 'extensions/station/thermal.parquet') ORDER BY id,d)
 TO 'prism/thermal.tmp.parquet' (FORMAT parquet,compression zstd);
WITH ranked AS (SELECT id,lat,lon,d,tmin,tmax,file_row_number+1 AS pos
 FROM read_parquet('prism/thermal.tmp.parquet',file_row_number=true)),
ordered AS (SELECT *,row_number() OVER(ORDER BY id) AS site FROM 'stations.parquet' WHERE state<>'AK')
SELECT if(count(*)=622*10958 AND countif(pos<>(site-1)*10958+1+(d-DATE '1996-01-01')
 OR NOT isfinite(tmin) OR NOT isfinite(tmax) OR tmin IS NULL OR tmax IS NULL)=0,
 'pass',error('PRISM dates')) AS calendar FROM ranked JOIN ordered USING(id,lat,lon);
