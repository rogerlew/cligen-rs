SET threads=1;
CREATE TEMP TABLE sites AS FROM 'sites.csv';
CREATE TEMP TABLE blocks AS
SELECT station,unnest(range(greatest(a,341888),least(a+w,368192)))::INT-341888 AS idx,w
FROM read_csv('@MASK@/dev/US*/blocks.csv',header=false,columns={'station':'VARCHAR','a':'INTEGER','w':'INTEGER','role':'VARCHAR'})
JOIN sites USING(station) WHERE a<368192 AND a+w>341888 AND role='dev';
SELECT IF(count(*)=count(distinct (station,idx)) AND bool_and(w IN (1,6,24,168,720)),'ok',error('blocks')) FROM blocks;
CREATE TEMP TABLE labels AS
SELECT string_split(filename,'/')[-2] AS station,t-341888 AS idx,element,actual
FROM read_parquet('@MASK@/dev/US*/answers.parquet',filename=true)
WHERE t>=341888 AND t<368192 AND station IN (SELECT station FROM sites) AND element IN ('temperature','relative_humidity','dew_point_temperature','precipitation');
SELECT IF(count(*)=count(distinct (station,idx,element)) AND bool_and(isfinite(actual)) AND count(*)=(SELECT count(*) FROM labels JOIN blocks USING(station,idx)),'ok',error('label keys')) FROM labels;
CREATE TEMP TABLE ref AS
SELECT station,idx,w,max(actual) FILTER(element='temperature') AS t,max(actual) FILTER(element='relative_humidity') AS rh,
 max(actual) FILTER(element='dew_point_temperature') AS td,max(actual) FILTER(element='precipitation') AS rain
FROM blocks LEFT JOIN labels USING(station,idx) GROUP BY station,idx,w;
SELECT IF(bool_and(c.t[idx+1] IS NULL AND c.rh[idx+1] IS NULL AND c.td[idx+1] IS NULL AND c.rain[idx+1] IS NULL),'ok',error('unmasked')) FROM ref JOIN 'fixture/inputs/channels.parquet' c USING(station);
COPY (FROM ref ORDER BY station,idx) TO 'fixture/private/truth.parquet' (FORMAT parquet,compression zstd);
COPY (SELECT station,idx,t FROM ref WHERE t IS NOT NULL ORDER BY station,idx) TO 'conditional/inputs/temperature.parquet' (FORMAT parquet,compression zstd);
COPY (SELECT station,count(*) AS blocked,count(t) AS t,count(rh) AS rh,count(td) AS td,
 countif(t IS NOT NULL AND td IS NOT NULL AND rh>0) AS conversions,
 countif(t IS NOT NULL AND rh IS NOT NULL) AS paired_rh,
 countif(t IS NOT NULL AND td IS NOT NULL) AS paired_td,
 countif(rain>0 AND rh IS NOT NULL) AS wet_rh
 FROM ref GROUP BY station ORDER BY station) TO 'cases.csv' (header);
