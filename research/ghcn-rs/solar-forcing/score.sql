SET threads=1;
SET memory_limit='4GB';
CREATE TEMP TABLE target AS
SELECT station,fold,offset_hours,accepted FROM sites WHERE @FILTER@;
CREATE TEMP TABLE forecasts AS
SELECT parse_filename(filename,true) station,string_split(filename,'/')[-2] fold,* EXCLUDE(filename)
FROM read_parquet('runs/10/@P@/*/*.parquet',filename=true);
SELECT IF(count(*)=@N@*26304 AND count(DISTINCT (station,hour))=count(*)
 AND countif(hour BETWEEN 341888 AND 368191)=count(*)
 AND countif(isfinite(F0+F1+F2+F3+F4+light) AND least(F0,F1,F2,F3,F4)>=0 AND F0<=light
  AND least(calibration_sites,historical_sites,nearby_reports)>=0)=count(*)
 AND countif(light=0 AND F0+F1+F2+F3+F4>0)=0
 AND countif(nearby_reports=0 AND F3<>F2)=0
 AND countif(historical_sites=0 AND F4<>F0)=0
 AND countif(calibration_sites=0 AND (F1<>F0 OR F2<>F0))=0,
 'ok',error('coverage or fallback')) AS forecasts FROM forecasts;
CREATE TEMP TABLE pairs AS
SELECT *, (TIMESTAMP '1980-01-01'+(hour+offset_hours)*INTERVAL '1 hour')::DATE AS day
FROM forecasts JOIN target USING(station,fold) JOIN records USING(station,hour) ORDER BY station,hour;
SELECT IF(count(*)=@N@*26304 AND countif(era=F0)=count(*) AND count(truth)=@ACCEPTED@
 AND countif(day=DATE '2020-02-29')=@N@*24,'ok',error('keys or clock')) AS matched FROM pairs;
COPY (SELECT station,fold,count(truth) AS n,
 countif(truth IS NOT NULL AND light>20) daylight,
 countif(truth IS NOT NULL AND light>20 AND nearby_reports>0) supported,
 round(avg(calibration_sites) FILTER(light>20),2) AS calibration_sites,
 round(avg(historical_sites) FILTER(light>20),2) AS historical_sites
 FROM pairs GROUP BY station,fold ORDER BY station) TO '@P@-support.csv' (header);
CREATE TEMP TABLE metrics AS
WITH hourly AS (
 SELECT station,day,light,nearby_reports,truth,F0,F1,F2,F3,F4 FROM pairs WHERE truth IS NOT NULL
), sums AS (
 SELECT station,day,sum(truth)*0.0036 truth,sum(F0)*0.0036 F0,sum(F1)*0.0036 F1,
   sum(F2)*0.0036 F2,sum(F3)*0.0036 F3,sum(F4)*0.0036 F4
 FROM hourly GROUP BY station,day HAVING count(*)=24
), data AS (
 SELECT station,light,nearby_reports,arm,pred-truth err FROM
  (UNPIVOT hourly ON F0,F1,F2,F3,F4 INTO NAME arm VALUE pred)
), types AS (
 SELECT station,arm,case when light>20 then 'daylight' when light=0 then 'dark' else 'dim' end AS scope,err FROM data
 UNION ALL SELECT station,arm,'hourly',err FROM data
 UNION ALL SELECT station,arm,if(nearby_reports>0,'near','far'),err FROM data WHERE light>20
 UNION ALL SELECT station,arm,'daily',pred-truth FROM (UNPIVOT sums ON F0,F1,F2,F3,F4 INTO NAME arm VALUE pred)
)
SELECT station,arm,scope,count(*) n,sum(err) bias_sum,sum(abs(err)) abs_sum,sum(err*err) sq_sum
FROM types GROUP BY station,arm,scope;
CREATE TEMP TABLE skill AS
SELECT scope,station,arm,n,bias_sum/n bias,abs_sum/n mae,sqrt(sq_sum/n) rmse,
 abs_sum/n-first_value(abs_sum/n) OVER(PARTITION BY scope,station ORDER BY arm) delta
FROM metrics;
SELECT IF(count(*)=@N@*10 AND min(n)>0,'ok',error('paired coverage')) AS paired
FROM skill WHERE scope IN ('daylight','daily');
COPY (SELECT scope,station,arm,n,round(bias,6) bias,round(mae,6) mae,round(rmse,6) rmse
FROM skill WHERE scope IN ('daylight','daily') ORDER BY scope,station,arm) TO '@P@-sites.csv' (header);
CREATE TEMP TABLE summary AS
SELECT scope,arm,count(*) stations,sum(n) cases,countif(delta<0) wins,
 avg(mae) station_mae,avg(delta) AS delta,avg(bias) station_bias,
 sum(bias*n)/sum(n) bias,sum(mae*n)/sum(n) mae,sqrt(sum(rmse*rmse*n)/sum(n)) rmse
FROM skill GROUP BY scope,arm;
COPY (SELECT scope,arm,stations,cases,wins,round(station_mae,6) station_mae,round(delta,6) delta,
 round(station_bias,6) station_bias,round(bias,6) bias,round(mae,6) mae,round(rmse,6) rmse
 FROM summary ORDER BY scope,arm) TO '@P@-summary.csv' (header);
CREATE TEMP TABLE bootstrap AS
WITH draws AS (
 SELECT b,j,('0x'||left(sha256('20261228/'||b||'/'||j),16))::UBIGINT % @N@ AS idx
 FROM range(10000) r(b),range(@N@) k(j)
), indexed AS (
 SELECT *,row_number() OVER (PARTITION BY scope,arm ORDER BY station)-1 AS idx
 FROM skill WHERE scope IN ('daylight','daily')
)
SELECT b,scope,arm,avg(delta ORDER BY j) AS delta FROM indexed JOIN draws USING(idx) GROUP BY b,scope,arm;
COPY (SELECT scope,arm,round(quantile_cont(delta,0.025),6) lo,round(quantile_cont(delta,0.975),6) hi
FROM bootstrap GROUP BY scope,arm HAVING count(*)=10000 ORDER BY scope,arm) TO '@P@-ci.csv' (header);
