SET threads=1;
CREATE TEMP TABLE obs AS
SELECT parse_filename(filename,true) station,* EXCLUDE(filename)
FROM read_parquet('@ROOT@/fixture/inputs/*.parquet',filename=true);
CREATE TEMP TABLE reference AS
SELECT parse_filename(filename,true) station,* EXCLUDE(filename)
FROM read_parquet('@ROOT@/fixture/private/*.parquet',filename=true);
CREATE TEMP TABLE forecasts AS
SELECT parse_filename(filename,true) station,* EXCLUDE(filename)
FROM read_parquet('@RUN@/forecasts/*.parquet',filename=true);
CREATE TEMP TABLE pairs AS
SELECT *,TIMESTAMP '1980-01-01'+(hour+offset_hours)*INTERVAL '1 hour' AS local_time
FROM obs JOIN reference USING(station,hour) JOIN forecasts USING(station,hour);
SELECT IF(count(*)=29*26304 AND count(distinct(station,hour))=29*26304 AND
  min(hour)=341888 AND max(hour)=368191 AND count(distinct station)=29 AND
  countif(block>0)=32161 AND countif(block>0 AND truth IS NOT NULL)=32161 AND
  count(truth)=758284 AND countif(obs IS DISTINCT FROM IF(block>0,NULL,truth))=0 AND
  countif(hour IN (341888,368191) AND obs IS NOT NULL)=58 AND
  countif(local_time::date=DATE '2020-02-29')=29*24 AND
  countif(isfinite(light) AND light>=era AND era>=0)=29*26304,
  'calendar and mask verified',error('calendar or mask')) AS preflight FROM pairs;
CREATE TEMP TABLE panel AS
UNPIVOT pairs ON S0,S1,S2,S3,S4,S5 INTO NAME arm VALUE pred;
SELECT IF(count(*)=29*26304*6 AND bool_and(isfinite(pred) AND pred>=0) AND
  countif(obs IS NOT NULL AND obs<>pred)=0 AND
  countif(obs IS NULL AND arm='S0' AND pred<>era)=0 AND
  countif(obs IS NULL AND light=0 AND pred<>0)=0,
  'predictions verified',error('coverage or preservation')) AS checks FROM panel;
CREATE TEMP TABLE cases AS
SELECT station,arm,block,local_time::date AS day,light,truth,pred,pred-truth AS err
FROM panel WHERE block>0 AND truth IS NOT NULL ORDER BY station,arm,hour;
CREATE TEMP TABLE metrics AS
WITH cuts AS (
  SELECT 'hourly' AS scope,* FROM cases
  UNION ALL SELECT 'daylight',* FROM cases WHERE light>20
  UNION ALL SELECT 'dark',* FROM cases WHERE light=0
  UNION ALL SELECT 'dim',* FROM cases WHERE light>0 AND light<=20
  UNION ALL SELECT 'daylight-'||block||'h',* FROM cases WHERE light>20
  UNION ALL SELECT 'daily-MJ',station,arm,0,day,NULL,sum(truth)*0.0036,sum(pred)*0.0036,sum(err)*0.0036
    FROM cases GROUP BY station,arm,day HAVING count(*)=24 AND min(block)>=24
)
SELECT scope,arm,if(grouping(station)=1,'ALL',station) AS site,
  count(*) AS n,round(avg(truth),5) AS observed,round(avg(pred),5) AS predicted,
  round(avg(err),5) AS bias,round(avg(abs(err)),5) AS mae,round(sqrt(avg(err*err)),5) AS rmse
FROM cuts GROUP BY GROUPING SETS ((scope,arm),(scope,arm,station));
COPY (FROM metrics WHERE site='ALL' ORDER BY scope,arm) TO '@RUN@/summary.csv' (HEADER);
COPY (FROM metrics WHERE site<>'ALL' AND scope IN ('daylight','daily-MJ') ORDER BY scope,site,arm)
  TO '@RUN@/sites.csv' (HEADER);
-- Post-score diagnostics only. Keep all sites in the primary comparison.
COPY (
 WITH sunny AS (FROM cases WHERE light>20),
 errors AS (SELECT station,arm,avg(abs(err)) AS mae FROM sunny GROUP BY ALL),
 ranks AS (SELECT *,rank() OVER(PARTITION BY station ORDER BY mae) AS place FROM errors),
 sensitivity AS (
 SELECT arm,round(avg(abs(err)) FILTER(station<>'USW00004223'),5) AS mae_without_darrington
 FROM sunny GROUP BY arm
 )
 SELECT r.arm,countif(r.place=1) AS best,countif(r.mae<b.mae) AS better_than_grid,
   round(avg(r.mae),5) AS station_mean_mae,first(s.mae_without_darrington) AS mae_without_darrington
 FROM ranks r JOIN errors b ON r.station=b.station AND b.arm='S0'
 JOIN sensitivity s ON r.arm=s.arm GROUP BY r.arm ORDER BY r.arm
) TO '@RUN@/sensitivity.csv' (HEADER);
