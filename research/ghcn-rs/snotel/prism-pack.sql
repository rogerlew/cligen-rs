.bail on
SET threads=8;
CREATE TEMP TABLE obs AS SELECT Name,Latitude,Longitude,"Elevation (m)"::INT AS z,
 Date::DATE AS d,"ppt (mm)"::DOUBLE AS mm
 FROM read_csv('batch-??.stage/prism/ppt.part',skip=10,header=true,parallel=false);
SELECT if(count(*)=getvariable('sites')*getvariable('days') AND count(mm)=count(*) AND count(z)=count(*)
 AND countif(NOT isfinite(mm) OR mm<0 OR Latitude IS NULL OR Longitude IS NULL)=0,
 'pass',error('provider values')) AS observations FROM obs;
CREATE TEMP TABLE linked AS SELECT s.id,s.Latitude AS lat,s.Longitude AS lon,o.z,o.d,o.mm
 FROM obs o JOIN 'sites.csv' s USING(Name)
 WHERE abs(o.Latitude-s.Latitude)<=0.000051 AND abs(o.Longitude-s.Longitude)<=0.000051;
WITH check_sites AS (SELECT id,count(*) AS n,count(DISTINCT d) AS dates,min(d) AS a,max(d) AS b,
 countif(month(d)=2 AND day(d)=29) AS leap,count(DISTINCT z) elevations FROM linked GROUP BY id)
SELECT if(count(*)=getvariable('sites') AND countif(n<>getvariable('days') OR dates<>getvariable('days') OR a<>getvariable('start_date')
 OR b<>getvariable('end_date') OR leap<>getvariable('leaps') OR elevations<>1)=0,
 'pass',error('site, calendar or coordinates')) AS calendar FROM check_sites;
SET threads=1;
COPY (FROM linked ORDER BY id,d) TO 'precip.tmp.parquet' (FORMAT parquet,compression zstd);
SELECT if(count(*)=0,'pass',error('Parquet mismatch')) AS packed FROM (
 FROM linked EXCEPT ALL FROM 'precip.tmp.parquet');
