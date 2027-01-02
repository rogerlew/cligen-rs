SET threads=10;
CREATE TEMP TABLE sites AS FROM 'sites.csv';
CREATE TEMP TABLE loc AS FROM read_csv('locations',delim=' ',header=false,columns={'station':'VARCHAR','lat':'DOUBLE','lon':'DOUBLE'});
CREATE TEMP TABLE src AS SELECT string_split(filename,'/')[-2] station, string_split(filename,'/')[-3] AS role,element,a,a+len(vals) AS stop,vals
FROM read_parquet('@N@/mask-1397b0e217b4e086/*/US*/inputs.parquet',filename=true)
WHERE element IN ('temperature','relative_humidity','dew_point_temperature') AND station IN (SELECT station FROM loc);
SELECT IF(count(*)=413 AND count(DISTINCT station)=413 AND bool_and(role=coalesce(expected,'dev')),'ok',error('roles')) FROM
(SELECT station,role FROM (SELECT DISTINCT station,role FROM src)) t LEFT JOIN (SELECT station,role AS expected FROM sites) s0 USING(station);
CREATE TEMP TABLE channels AS SELECT station,element,a,stop,
 list_transform(range(306824,333128), lambda i:if(i>=a AND i<stop,vals[i-a+1],NULL)) x
FROM src WHERE station NOT IN (SELECT station FROM sites) OR (a<=306824 AND stop>=333128);
CREATE TEMP TABLE targets AS FROM channels WHERE station IN (SELECT station FROM sites);
SELECT IF(countif(element='temperature')=64 AND countif(element='relative_humidity')=64
 AND bool_and(len(x)=26304 AND (element='dew_point_temperature' OR list_count(x)>=26304*0.85))
 AND count(*)=count(DISTINCT (station,element)),'ok',error('support')) FROM targets;
CREATE TEMP TABLE b AS SELECT station,greatest(a,306824)-306824 AS i,least(a+w,333128)-306824 AS j,w::INTEGER w
FROM read_csv('@N@/mask-1397b0e217b4e086/*/US*/blocks.csv',header=false,columns={'station':'VARCHAR','a':'INTEGER','w':'INTEGER','role':'VARCHAR'})
JOIN sites USING(station,role) WHERE a<333128 AND a+w>306824;
SELECT IF(count(DISTINCT station)=64 AND bool_and(i<j AND (prev IS NULL OR prev<=i) AND list_count(list_slice(x,i+1,j))=0 AND w IN (1,6,24,168,720)
AND i+306824>=a AND j+306824<=stop),'ok',error('block')) FROM
(SELECT *,lag(j) OVER(PARTITION BY station ORDER BY i) prev FROM b) JOIN targets USING(station);
SELECT IF(date_diff('hour',timestamp '1980-01-01',timestamp '2015-01-01 08:00')=306824 AND
timestamp '2015-01-01 08:00'+interval '424 days'=timestamp '2016-02-29 08:00' AND
date_diff('hour',timestamp '1980-01-01',timestamp '2018-01-01 08:00')=333128,'ok',error('axis'));
ATTACH '@N@/panels.duckdb' AS panel (READ_ONLY);
CREATE TEMP TABLE candidates AS SELECT station,element,unnest(range(i,j))::INTEGER AS idx,w FROM b JOIN targets USING(station);
CREATE TEMP TABLE gaps AS SELECT station,element,date_diff('hour',TIMESTAMP '2015-01-01 08:00',first_hour) AS i,n_hours
FROM panel.gaps WHERE (station,element) IN (SELECT station,element FROM targets)
AND last_hour>=TIMESTAMP '2015-01-01 08:00' AND first_hour<TIMESTAMP '2018-01-01 08:00';
CREATE TEMP TABLE expected AS SELECT c.* FROM candidates c ANTI JOIN gaps g ON c.station=g.station AND c.element=g.element AND c.idx>=g.i AND c.idx<g.i+g.n_hours;
CREATE TEMP TABLE audit AS SELECT station,element,a,stop,list_count(x) AS visible,blocked,coalesce(hidden,0) AS hidden,26304-visible-coalesce(hidden,0) AS natural_gaps
FROM targets JOIN (SELECT station,sum(j-i) blocked FROM b GROUP BY station) USING(station)
LEFT JOIN (SELECT station,element,count(*) hidden FROM expected GROUP BY station,element) USING(station,element);
SELECT IF(bool_and(natural_gaps>=0 AND hidden>0 AND hidden<=blocked),'ok',error('keys')) FROM audit;
SELECT element,count(*),sum(visible),sum(blocked),sum(hidden),sum(natural_gaps) FROM audit GROUP BY element;
COPY (FROM audit ORDER BY station,element) TO 'audit.csv' (header);
COPY (FROM expected WHERE element<>'temperature' ORDER BY station,element,idx) TO 'private/expected.parquet' (format parquet,compression zstd);
COPY (SELECT station,first(x) FILTER(element='temperature') AS t,first(x) FILTER(element='relative_humidity') AS rh,
 first(x) FILTER(element='dew_point_temperature') AS td FROM channels GROUP BY station ORDER BY station)
TO 'base/channels.parquet' (format parquet,compression zstd);
