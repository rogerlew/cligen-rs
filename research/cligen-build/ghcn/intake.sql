-- UTC hourly reports and civil daily presence for eligibility. The later
-- station budget uses the stricter measurement and source flags separately.
SET threads=6;
SET memory_limit='6GB';
CREATE TEMP TABLE ids AS SELECT DISTINCT station FROM 'hourly/receipts.csv';
COPY (SELECT substr(line,1,11) AS station,trim(substr(line,13,8)) AS lat,trim(substr(line,22,9)) AS lon
 FROM read_csv('noaa.txt',columns={'line':'VARCHAR'},delim='|',header=false,quote='')
 WHERE substr(line,1,11) IN (FROM ids) ORDER BY station) TO 'stations.csv' (HEADER);
SELECT if(count(*)=5543 AND count(DISTINCT station)=5543,'ok',error('GHCN coordinates')) FROM 'stations.csv';
CREATE TEMP TABLE months AS SELECT station,month_start,line FROM 'daily/monthly-*.parquet'
 SEMI JOIN ids USING(station) WHERE element='PRCP';
CREATE TEMP TABLE flags AS WITH cells AS (
 SELECT station,month_start+i::INT AS dt,substring(line,22+8*i,8) AS cell
 FROM months CROSS JOIN range(31) t(i) WHERE dt<=last_day(month_start))
 SELECT station,dt FROM cells WHERE cell[:5]::INT>=0 AND cell[6] NOT IN ('P','I') AND cell[7]=' ';
COPY (WITH bounds AS (SELECT station,min(dt) a,max(dt) b FROM flags GROUP BY station),
 axis AS (SELECT station,a,i,a+i::INT AS dt FROM bounds,range(0,b-a+1) t(i))
 SELECT station,a-date '1980-01-01' AS first_index,count(f.dt) AS valid_days,
 string_agg(if(f.dt IS NULL,'0','1'),'' ORDER BY i) AS mask
 FROM axis LEFT JOIN flags f USING(station,dt) GROUP BY station,a ORDER BY station)
 TO 'daily.csv' (HEADER);
