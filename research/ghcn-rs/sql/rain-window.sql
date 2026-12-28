-- Run from the experiment work directory. These links resolve only station metadata and gap summaries.
ATTACH '../../../20261226-ghcn/raw/hourly/ghcnh-us.duckdb' AS catalog (READ_ONLY);
ATTACH '../../../20261226-ghcn/raw/hourly/national/panels.duckdb' AS audit (READ_ONLY);
CREATE TEMP TABLE dev AS
SELECT station,lat,lon,bool_or(element='precipitation') AS rain
FROM read_csv('roster.csv') JOIN catalog.stations USING(station)
GROUP BY 1,2,3;
SELECT IF(countif(rain)=202 AND countif(NOT rain)=1075,'ok',error('wrong development roster')) FROM dev;
CREATE TEMP TABLE distances AS
SELECT a.station AS target,b.station AS donor,12742000*asin(sqrt(
    sin(radians(a.lat-b.lat)/2)^2+cos(radians(a.lat))*cos(radians(b.lat))*sin(radians(a.lon-b.lon)/2)^2
)) AS meters FROM dev a CROSS JOIN dev b WHERE a.rain AND NOT b.rain;
CREATE TEMP TABLE edges AS
SELECT target,donor,round(meters)::INTEGER AS meters FROM distances
WHERE meters<=150000 AND donor NOT IN (SELECT donor FROM distances WHERE meters<=1000);
CREATE TEMP TABLE periods AS
SELECT station,yr,make_timestamp(yr,1,1,0,0,0) AS a,make_timestamp(yr+1,1,1,0,0,0) AS b,
date_diff('hour',a,b)::INT AS hours,
date_diff('hour',greatest(first_hour,a),least(last_hour+interval '1 hour',b)) AS span
FROM audit.quality CROSS JOIN range(1980,2026) y(yr)
WHERE element='precipitation' AND NOT eligible AND station IN (SELECT donor FROM edges)
AND 100*span>=95*hours;
CREATE TEMP TABLE outages AS
SELECT station,first_hour,last_hour,unnest(range(year(first_hour),year(last_hour)+1)) AS yr
FROM audit.gaps WHERE element='precipitation' AND station IN (SELECT station FROM periods);
CREATE TEMP TABLE accepted AS
SELECT station,yr,hours,span-coalesce(sum(date_diff('hour',greatest(first_hour,a),
        least(last_hour+interval '1 hour',b))) FILTER (first_hour IS NOT NULL),0) AS valid
FROM periods LEFT JOIN outages USING(station,yr)
GROUP BY station,yr,hours,span HAVING 100*valid>=95*hours;
COPY (FROM accepted ORDER BY station,yr) TO 'accepted.csv' (HEADER);
COPY (FROM edges WHERE donor IN (SELECT station FROM accepted) ORDER BY target,meters,donor)
 TO 'edges.csv' (HEADER);
SELECT count(DISTINCT donor) AS candidates,count(DISTINCT target) AS targets FROM edges;
SELECT count(DISTINCT station) AS donors,count(*) AS donor_years,sum(hours),sum(valid) FROM accepted;
