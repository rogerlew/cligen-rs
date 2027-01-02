.bail on
-- Run in the paused original cache after audit.sh. Only request missing
-- sensor-years. Successful segments of partial replies remain in the base.
CREATE TEMP TABLE needed AS
WITH jobs AS (
 SELECT station,duration,y,z,unnest(string_split(elements,',')) AS element,
        string_split(coalesce(salvaged,''),',') AS captured
 FROM 'audit/remaining.parquet'
 WHERE duration='DAILY' OR contains(job,'_HOURLY_0_'))
SELECT station,duration,jobs.element,
 unnest(range(greatest(y,year(first_stamp)),least(z,year(last_stamp))+1)) AS yr
FROM jobs JOIN 'sensors.parquet' s ON station=s.id AND duration=s.freq AND jobs.element=s.element
WHERE NOT list_contains(captured,jobs.element)
 AND code IN ('PRCP','PREC','TOBS','TAVG','TMIN','TMAX','DPTP','RHUM','RHUMN','RHUMX','RHUMV',
 'WSPDV','WSPD','WSPDX','WDIRV','WDIR','WDIRZ','SNWD','WTEQ','SRAD','SRADV','SRADN','SRADX',
 'SWINV','SWOTV','LWINV','LWOTV','NTRDC','PRES','PVPV','SVPV');

-- Collapse consecutive years with identical sensors, bounded by AWDB's
-- 500,000-value ceiling even in a leap year.
CREATE TEMP TABLE jobs AS
WITH by_year AS (
 SELECT station,duration,yr,string_agg(element,',' ORDER BY element) AS codes,
        if(duration='HOURLY',54,1300)//count(*) AS span
 FROM needed GROUP BY station,duration,yr),
runs AS (
 SELECT *,yr-row_number() OVER (PARTITION BY station,duration,codes ORDER BY yr) AS run
 FROM by_year),
bounds AS (
 SELECT station,duration,codes,span,run,min(yr) AS lo,max(yr) AS hi FROM runs GROUP BY ALL),
chunks AS (
 SELECT *,unnest(range(lo,hi+1,span)) AS y FROM bounds)
SELECT replace(station,':','_')||'_'||duration||'_WX_'||y||'_'||least(y+span-1,hi) AS job,
 station,duration,y,least(y+span-1,hi) AS z,codes FROM chunks;
CREATE TEMP VIEW expanded AS
 SELECT station,duration,unnest(string_split(codes,',')) AS element,yr
 FROM jobs, LATERAL range(y,z+1) t(yr);
SELECT if(count(*)=0,'pass',error('sensor-year mismatch')) AS coverage FROM (
 (FROM expanded EXCEPT ALL FROM needed) UNION ALL (FROM needed EXCEPT ALL FROM expanded));
SELECT if(count(*)=count(DISTINCT job) AND count(*)>0 AND
 max((z-y+1)*len(string_split(codes,','))*if(duration='HOURLY',8784,366))<500000,
 'pass',error('job bounds')) AS limits FROM jobs;
SELECT duration,count(*) AS requests,count(DISTINCT station) AS stations FROM jobs GROUP BY 1;
COPY (FROM jobs ORDER BY duration,station,y) TO 'weather/queue' (HEADER false,DELIMITER ' ',QUOTE '');
