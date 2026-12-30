.bail on
SET threads=1;
COPY (SELECT u.station,coalesce(g.grp,-1) grp,u.state,u.lat,u.lon,CASE WHEN u.network='Alabama-USRCRN' THEN 'alabama'
 WHEN g.grp IS NULL THEN 'primary' ELSE 'replication' END cohort,u.network,n.location||' '||n.vector gauge
 FROM 'us.csv' u LEFT JOIN 'groups.csv' g USING(station)
 JOIN read_csv('names.tsv',all_varchar=true,delim='\t') n ON u.station='US'||n.wban AND n.network=u.network AND n.state=u.state
 WHERE u.network IN ('USCRN','Alabama-USRCRN') AND u.minutes=5 ORDER BY g.grp IS NULL,u.station) TO 'sites.csv' (HEADER);
CREATE VIEW s AS FROM 'sites.csv';
SELECT IF(count(*)=159 AND count(distinct station)=159 AND countif(cohort='primary')=25 AND countif(cohort='replication')=118
 AND countif(cohort='alabama' AND state='AL')=16,1,error('station cohorts')) FROM s;
CREATE TABLE d AS SELECT *,make_date(y,m,dom) dt FROM
 (SELECT *, (make_date(y,m,dom)-date '2006-01-01')::INT ordinal FROM 'days.parquet')
 JOIN s USING(station) JOIN read_csv('extra/*.csv') USING(station,ordinal);
SELECT IF(count(*)=159*7304 AND count(distinct(station,dt))=count(*) AND min(dt)=date '2006-01-01'
 AND max(dt)=date '2025-12-30' AND countif(m=2 AND dom=29)=795 AND
 countif((slots=288 AND phase BETWEEN 0 AND 3 AND depth BETWEEN peak AND 48*peak
 AND energy>=0 AND ((depth=0)=(phase=0)) AND mh BETWEEN peak/2 AND 2*peak
 AND mh<=depth AND (phase<>1 OR proxy)) OR (slots<288 AND phase=-1 AND depth IS NULL
 AND peak IS NULL AND energy IS NULL AND NOT proxy))=count(*),1,error('day mask')) FROM d;
SELECT IF(count(*)=1044472 AND count(d.depth)=908562 AND
 countif((d.slots,d.phase,d.depth,d.peak,d.energy)=(a.slots,a.phase,a.depth,a.peak,a.energy))=count(*),
 1,error('A5 inventory')) FROM d JOIN 'original.parquet' a USING(station,y,m,dom);
COPY (WITH mo AS (SELECT station,y,m,count(depth)=day(last_day(min(dt))) ok FROM d GROUP BY ALL),
 yr AS (SELECT station,y,countif(ok) AS nmo FROM mo GROUP BY ALL)
 SELECT cohort,y,count(*) AS dates,sum(slots) valid_bins,count(depth) complete_days,countif(phase=-1) gaps,
 countif(phase=0) dry,countif(phase=1) warm,countif(phase=2) no_temp,countif(phase=3) cold_risk,
 countif(proxy) proxy_warm, sum(nmo) FILTER(dom=1 AND m=1) complete_months,
 countif(nmo=12 AND dom=1 AND m=1) complete_years FROM d JOIN yr USING(station,y)
 GROUP BY ALL ORDER BY cohort,y) TO 'inventory.csv' (HEADER);
CREATE VIEW train AS FROM d WHERE dt<=date '2022-12-28';
CREATE VIEW future AS FROM d WHERE dt>=date '2023-01-03';
COPY (SELECT station,y,m,dom,depth,peak,ordinal,phase=1 AS strict FROM train WHERE phase=1 OR proxy
 ORDER BY station,dt) TO 'donors.parquet' (FORMAT PARQUET);
COPY (SELECT station,y,m,dom,depth FROM future WHERE phase=1 ORDER BY station,m,y,dom) TO 'queries.parquet' (FORMAT PARQUET);
COPY (SELECT station,y,m,dom,slots,phase,depth,if(dt<=date '2022-12-28',mh::INTEGER,NULL) AS peak FROM d ORDER BY station,dt)
 TO 'hourly.parquet' (FORMAT PARQUET);
COPY (WITH mo AS (SELECT station,y,m,count(depth)=day(last_day(min(dt))) ok FROM train GROUP BY ALL),
 yr AS (SELECT station,y,countif(ok) AS nmo FROM mo GROUP BY ALL),
 hist AS (SELECT station,count(depth) complete_train,countif(phase=1) warm_train,countif(proxy) proxy_train,
 sum(nmo) FILTER(dom=1 AND m=1) train_months,countif(nmo=12 AND dom=1 AND m=1) train_years FROM train JOIN yr USING(station,y) GROUP BY station)
 SELECT station,cohort,state,complete_train,warm_train,proxy_train,train_months,train_years,count(depth) complete_test,
 countif(phase=1) requests,countif(proxy) proxy_test FROM hist JOIN future USING(station) GROUP BY ALL ORDER BY station) TO 'calendar.csv' (HEADER);
SELECT IF(sum(requests) FILTER(cohort<>'alabama')=30927,1,error('A5 targets')) FROM 'calendar.csv';
-- Mask all later peaks. The two MX paths share the same rainfall and transitions.
COPY (SELECT station,y,m,dom,slots,phase,depth,if(dt<=date '2022-12-28',peak,NULL) AS peak
 FROM d ORDER BY station,dt) TO 'masked.parquet' (FORMAT PARQUET);
SELECT IF(count(*)=186911 AND countif(strict)=184114 AND max(ordinal)=6205,1,error('thermal drift')) FROM 'donors.parquet';
SELECT IF(count(*)=35865,1,error('external targets')) FROM 'queries.parquet';
SELECT IF(countif(cohort='alabama' AND train_months>=138 AND train_years>=1)=16,1,error('external history')) FROM 'calendar.csv';
SELECT IF(count(*)=116864 AND count(depth)=106306 AND sum(slots)=30897019,1,error('external masks')) FROM d WHERE cohort='alabama';
