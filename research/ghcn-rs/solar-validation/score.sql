SET threads=1;
CREATE TEMP TABLE obs AS
SELECT parse_filename(filename,true) station,* EXCLUDE(filename)
FROM read_parquet('@ROOT@/fixture/inputs/*.parquet',filename=true);
CREATE TEMP TABLE reference AS
SELECT parse_filename(filename,true) station,* EXCLUDE(filename)
FROM read_parquet('@ROOT@/fixture/private/*.parquet',filename=true);
CREATE TEMP TABLE forecasts AS
SELECT parse_filename(filename,true) station,* EXCLUDE(filename)
FROM read_parquet('@FORECAST@/*.parquet',filename=true);
CREATE TEMP TABLE pairs AS
SELECT *,TIMESTAMP '1980-01-01'+(hour+offset_hours)*INTERVAL '1 hour' AS local_time
FROM obs JOIN reference USING(station,hour) JOIN forecasts USING(station,hour);
SELECT IF(count(*)=71*26304 AND count(distinct(station,hour))=71*26304 AND
  min(hour)=306824 AND max(hour)=333127 AND count(distinct station)=71 AND
  countif(block>0)=70727 AND countif(block>0 AND truth IS NOT NULL)=70715 AND
  count(truth)=1864357 AND countif(obs IS DISTINCT FROM IF(block>0,NULL,truth))=0 AND
  countif(hour IN (306824,333127) AND obs IS NOT NULL)=142 AND
  countif(local_time::date=DATE '2016-02-29')=71*24 AND
  countif(isfinite(light) AND light>=era AND era>=0)=71*26304,
  'calendar and mask verified',error('calendar or mask')) AS preflight FROM pairs;
CREATE TEMP TABLE panel AS
UNPIVOT pairs ON S0,S1,S2 INTO NAME arm VALUE pred;
SELECT IF(count(*)=71*26304*3 AND bool_and(isfinite(pred) AND pred>=0) AND
  countif(obs IS NOT NULL AND obs<>pred)=0 AND
  countif(obs IS NULL AND arm='S0' AND pred<>era)=0 AND
  countif(obs IS NULL AND light=0 AND pred<>0)=0,
  'predictions verified',error('coverage or preservation')) AS checks FROM panel;
CREATE TEMP TABLE cases AS
SELECT station,arm,block,local_time::date AS day,light,truth,pred,pred-truth AS err
FROM panel WHERE block>0 AND truth IS NOT NULL ORDER BY station,arm,hour;
CREATE TEMP TABLE stations AS
SELECT station,role,accepted,blocked,hidden FROM '@ART@/preflight.csv' WHERE status='included';
SELECT IF(count(*)=71 AND countif(role='test')=7 AND
  bool_and(accepted=n AND blocked=b AND hidden=h AND n-h>=0.85*26304),
  'station support verified',error('sites')) AS support
FROM stations JOIN (SELECT station,count(truth) n,countif(block>0) b,countif(block>0 AND truth IS NOT NULL) h
  FROM pairs GROUP BY station) USING(station);
CREATE TEMP TABLE cuts AS
WITH slices AS (
  SELECT 'hourly' AS scope,* FROM cases
  UNION ALL SELECT 'daylight',* FROM cases WHERE light>20
  UNION ALL SELECT 'dark',* FROM cases WHERE light=0
  UNION ALL SELECT 'dim',* FROM cases WHERE light>0 AND light<=20
  UNION ALL SELECT 'daylight-'||block||'h',* FROM cases WHERE light>20
  UNION ALL SELECT 'daily-MJ',station,arm,0,day,NULL,sum(truth)*0.0036,sum(pred)*0.0036,sum(err)*0.0036
    FROM cases GROUP BY station,arm,day HAVING count(*)=24
)
SELECT s.*,cohort FROM slices s JOIN stations USING(station),
LATERAL (VALUES ('all'),(role)) t(cohort) ORDER BY cohort,scope,arm,station,day;
COPY (SELECT cohort,scope,arm,count(distinct station) AS sites,count(*) AS n,
  round(avg(truth),5) AS observed,round(avg(pred),5) AS predicted,
  round(avg(err),5) AS bias,round(avg(abs(err)),5) AS mae,round(sqrt(avg(err*err)),5) AS rmse
FROM cuts GROUP BY ALL ORDER BY cohort,scope,arm) TO '@RUN@/summary.csv' (HEADER);

CREATE TEMP TABLE contrasts AS
WITH site AS (
  SELECT scope,cohort,station,arm,count(*) n,avg(abs(err)) mae
  FROM cuts WHERE scope IN ('daylight','daily-MJ') GROUP BY ALL
)
SELECT scope,cohort,station,n,
 max(mae) FILTER (arm='S0') AS s0,max(mae) FILTER (arm='S1') AS s1,
 max(mae) FILTER (arm='S2') AS s2,
 row_number() OVER (PARTITION BY scope,cohort ORDER BY station)-1 AS idx
FROM site GROUP BY scope,cohort,station,n;
SELECT IF(countif(cohort='all' AND scope='daylight')=71 AND count(*)=count(s0+s1+s2),
 'paired stations verified',error('missing pairs')) AS pairs FROM contrasts;
COPY (SELECT scope,cohort,station,n,round(s0,6) s0,round(s1,6) s1,round(s2,6) s2
FROM contrasts WHERE cohort<>'all' ORDER BY scope,station) TO '@RUN@/sites.csv' (HEADER);

-- Sample complete station triplets, never individual hours.
CREATE TEMP TABLE bootstrap AS
WITH sizes AS (SELECT cohort,scope,count(*) AS size FROM contrasts GROUP BY ALL),
draws AS (
 SELECT cohort,scope,b,j,
  ('0x'||left(sha256('20261228/'||cohort||'/'||scope||'/'||b||'/'||j),16))::UBIGINT % size::UBIGINT AS idx
 FROM sizes,range(10000) r(b),LATERAL range(size) k(j)
)
SELECT cohort,scope,b,avg(s2-s0 ORDER BY j) d0,avg(s2-s1 ORDER BY j) d1
FROM draws JOIN contrasts USING(cohort,scope,idx)
GROUP BY cohort,scope,b;
COPY (
WITH ci AS (SELECT cohort,scope,
 quantile_cont(d0,0.025) l0,quantile_cont(d0,0.975) h0,
 quantile_cont(d1,0.025) l1,quantile_cont(d1,0.975) h1
 FROM bootstrap GROUP BY ALL HAVING count(*)=10000),
point AS (SELECT cohort,scope,count(*) sites,avg(s0) a0,avg(s1) a1,avg(s2) a2,
 countif(s2<s0) wins0,countif(s2<s1) wins1 FROM contrasts GROUP BY ALL)
SELECT cohort,scope,sites,round(a0,5) s0,round(a1,5) s1,round(a2,5) s2,
 wins0,round(a2-a0,5) d0,round(l0,5) lo0,round(h0,5) hi0,
 wins1,round(a2-a1,5) d1,round(l1,5) lo1,round(h1,5) hi1
FROM point JOIN ci USING(cohort,scope) ORDER BY cohort,scope
) TO '@RUN@/paired.csv' (HEADER);
