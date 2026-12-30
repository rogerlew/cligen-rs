ATTACH 'national.duckdb' AS n (READ_ONLY);
CREATE TABLE stations AS WITH bounds AS (
 SELECT station,max(first_hour) AS a,min(last_hour) AS b FROM n.quality
 WHERE element IN ('precipitation','temperature') GROUP BY station HAVING count(*)=2),
 base AS (SELECT r.station,r.cohort,r.offset_hours,trim(substr(line,42,30)) AS name,substr(line,39,2) AS state,
 substr(line,13,8)::DOUBLE AS latitude,substr(line,22,9)::DOUBLE AS longitude,substr(line,32,6)::DOUBLE AS elevation_m,
 greatest(r.lo,date_diff('hour',TIMESTAMP '1980-01-01',a),140256-offset_hours) AS lo,
 least(r.hi,date_diff('hour',TIMESTAMP '1980-01-01',b)+1,403248) AS hi
 FROM 'grading/base.csv' r JOIN bounds USING(station)
 JOIN read_csv('noaa.txt',columns={'line':'VARCHAR'},delim='|',header=false,quote='') ON station=substr(line,1,11))
 SELECT *,hi-lo AS span_hours,TIMESTAMP '1980-01-01'+(lo+offset_hours)*interval '1 hour' AS first_local,
 TIMESTAMP '1980-01-01'+(hi-1+offset_hours)*interval '1 hour' AS last_local FROM base ORDER BY station;
SELECT cohort,count(*),count(DISTINCT station),sum(span_hours),min(span_hours),max(span_hours),min(first_local),max(last_local),
 countif(state NOT IN ('AK','HI')),countif(elevation_m NOT BETWEEN -500 AND 6000) FROM stations GROUP BY ALL;
COPY (SELECT station,name,state,offset_hours,first_local,last_local,span_hours FROM stations ORDER BY station)
 TO 'station-records.csv' (HEADER);
COPY (SELECT station,latitude,longitude,offset_hours,state,first_local,last_local,elevation_m FROM stations ORDER BY station) TO 'sites.csv' (HEADER);
SELECT IF(count(*)=1077 AND count(distinct station)=1077 AND sum(span_hours)=213529709 AND min(span_hours)=40275
 AND min(first_local)>='1996-01-01' AND max(last_local)<'2026-01-01' AND countif(state NOT IN ('AK','HI'))=1012
 AND date '2020-03-01'-date '2020-02-28'=2 AND date '2019-03-01'-date '2019-02-28'=1,
 'ok',error('calendar')) FROM stations;
