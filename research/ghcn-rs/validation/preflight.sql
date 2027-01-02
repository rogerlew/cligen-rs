SET threads=10;
CREATE TEMP TABLE targets AS FROM read_csv('sites.csv');
CREATE TEMP TABLE locations AS FROM read_csv('locations',delim=' ',header=false,columns={'station':'VARCHAR','lat':'DOUBLE','lon':'DOUBLE'});
CREATE TEMP TABLE station_inputs AS
SELECT string_split(filename,'/')[-2] station, string_split(filename,'/')[-3] AS role, a, vals
FROM read_parquet('@MASK@/*/US*/inputs.parquet',filename=true)
WHERE element='temperature' AND string_split(filename,'/')[-2] IN (SELECT station FROM locations);
CREATE TEMP TABLE obs AS
SELECT station,role,a,a+len(vals) AS stop,
list_transform(range(368216,394520), lambda i: if(i>=a AND i<a+len(vals),vals[i-a+1],NULL)) AS x
FROM station_inputs;
SELECT IF(count(*)=445 AND count(distinct station)=445 AND bool_and((role='test')=(station IN (SELECT station FROM targets))) AND
bool_and(len(x)=26304 AND (role='dev' OR (a<=368216 AND stop>=394520 AND list_count(x)>=0.85*26304))),'ok',error('support')) FROM obs;
CREATE TEMP TABLE b AS SELECT station,greatest(a,368216)-368216 AS i,least(a+w,394520)-368216 AS j,w
FROM read_csv('@MASK@/test/US*/blocks.csv',header=false,columns={'station':'VARCHAR','a':'INTEGER','w':'INTEGER','role':'VARCHAR'})
WHERE a<394520 AND a+w>368216 AND station IN (SELECT station FROM targets);
SELECT IF(bool_and(i<j AND (prev IS NULL OR prev<i) AND list_count(list_slice(x,i+1,j))=0 AND w IN (1,6,24,168,720)
 AND i+368216>a AND j+368216<stop),'ok',error('block')) FROM (SELECT *,lag(j) OVER (PARTITION BY station ORDER BY i) prev FROM b) JOIN obs USING(station);
SELECT IF(date_diff('hour',TIMESTAMP '1980-01-01',TIMESTAMP '2025-01-02 08:00')=394520 AND
timestamp '2022-01-02 08:00'+interval '788 days'=timestamp '2024-02-29 08:00','ok',error('calendar')) AS calendar;
COPY (SELECT station,role,26304 AS total,list_count(x) AS visible,masked,26304-list_count(x)-masked AS missing_outside_blocks
FROM obs JOIN (SELECT station,sum(j-i) masked FROM b GROUP BY station) USING(station) ORDER BY station) TO 'preflight.csv' (header);
COPY (FROM b ORDER BY station,i) TO 'blocks.parquet' (format parquet,compression zstd);
COPY (SELECT station,x FROM obs ORDER BY station) TO 'inputs/stations.parquet' (format parquet,compression zstd);
