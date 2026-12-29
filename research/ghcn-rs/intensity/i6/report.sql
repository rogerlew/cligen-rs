.bail on
SET threads=1;
CREATE TABLE scores AS SELECT parse_dirname(filename) AS panel,* EXCLUDE(filename)
 FROM read_parquet('*/scores.parquet',filename=true);
CREATE TABLE intervals AS SELECT parse_dirname(filename) AS panel,* EXCLUDE(filename)
 FROM read_csv('*/bootstrap.csv',filename=true);
CREATE TABLE expected(panel VARCHAR,sites INTEGER,events INTEGER);
INSERT INTO expected VALUES ('spatial',21,9785),('temporal',119,24490),('common',116,24199),
 ('external',24,22176),('matched',24,22176);
WITH observed AS (
 SELECT panel,model,count(DISTINCT station) AS sites,count(*) AS events,count(DISTINCT key) AS keys
 FROM scores GROUP BY ALL)
SELECT IF(count(*)=15 AND countif(o.sites=e.sites AND o.events=e.events AND o.keys=e.events
 AND model IN ('uniform','single','multi'))=15,'pass',error('score keys')) AS panels
FROM observed o LEFT JOIN expected e USING(panel);
SELECT IF(countif(crps>=0 AND (model!='uniform' OR
 (abs(crps-(2*p30_100-h100)/100.)<1e-9 AND abs(mae-crps)<1e-9 AND abs(bias+mae)<1e-9
 AND width=0 AND abs(brier-(if(h100>2800,1,0)-if(p30_100>1400,1,0))^2)<1e-9)))=count(*),
 'pass',error('uniform')) AS control FROM scores;
WITH delta AS (
 SELECT * EXCLUDE(panel) FROM scores WHERE panel='common'
 EXCEPT ALL SELECT * EXCLUDE(panel) FROM scores WHERE panel='temporal')
SELECT IF(count(*)=0,'pass',error('changed common predictions')) AS shared FROM delta;
CREATE TABLE resolution AS
 SELECT a.station,a.key,a.p30_100 AS p30,b.p30_100 AS p30_five,
   a.p60_100 AS p60,b.p60_100 AS p60_five,a.h100 AS h
 FROM scores a JOIN scores b USING(key,station,model,h100)
 WHERE a.panel='external' AND b.panel='matched' AND a.model='multi';
SELECT IF(count(*)=22176 AND countif(p30>=p30_five AND p60>=p60_five)=22176,
 'pass',error('external comparison')) AS paired FROM resolution;
COPY (SELECT count(*) AS events,countif(p30>p30_five) AS larger_30,countif(p60>p60_five) AS larger_60,
 round(avg(p30)/50,7) AS native_i30,round(avg(p30_five)/50,7) AS matched_i30,
 round(avg(p30-p30_five)/50,7) AS delta_i30,max(p30-p30_five)/50 AS max_delta_i30,
 round(avg(p60-p60_five)/100,7) AS delta_i60,max(p60-p60_five)/100 AS max_delta_i60,
 countif(p30>1400 AND p30_five<=1400) AS lost_tail
 FROM resolution) TO 'resolution.csv' (HEADER);

CREATE TABLE groups AS
 SELECT *,unnest(['all',if(h100<=100,'h<=1',if(h100>=1000,'h>=10','1<h<10')),
 if(p30_100>h100,'ratio>2','ratio<=2')]) AS segment FROM scores;
CREATE TABLE grouped AS
SELECT panel,model,segment,station,state,count(*) AS events,countif(p30_100>1400) AS tail,
       avg(bias) FILTER (WHERE p30_100>1400) AS tail_bias,
       avg(COLUMNS('^(crps|mae|bias|coverage|width|brier|timing|nearest|wet_mae|wet_bias|concentration|alignment)$'))
FROM groups GROUP BY ALL;
CREATE VIEW totals AS
 SELECT 'site' AS weight,panel,model,segment,count(*) AS sites,sum(events) AS events,sum(tail) AS tail,
 count(tail_bias) AS tail_sites,avg(tail_bias) AS tail_bias,
 avg(COLUMNS('^(crps|mae|bias|coverage|width|brier|timing|nearest|wet_mae|wet_bias|concentration|alignment)$'))
 FROM grouped GROUP BY ALL
 UNION ALL
 SELECT 'pooled',panel,model,segment,count(DISTINCT station),count(*),countif(p30_100>1400),
 count(DISTINCT station) FILTER (WHERE p30_100>1400),avg(bias) FILTER (WHERE p30_100>1400),
 avg(COLUMNS('^(crps|mae|bias|coverage|width|brier|timing|nearest|wet_mae|wet_bias|concentration|alignment)$'))
 FROM groups GROUP BY ALL;
COPY (SELECT panel,weight,model,segment,sites,events,tail,tail_sites,
      round(COLUMNS(* EXCLUDE(panel,weight,model,segment,sites,events,tail,tail_sites)),7)
      FROM totals ORDER BY panel,segment,weight,model) TO 'metrics.csv' (HEADER);
COPY (WITH by_state AS (
  SELECT panel,state,model,count(*) AS sites,sum(events) AS events,avg(crps) AS crps,avg(mae) AS mae,
     avg(timing) AS timing,avg(brier) AS brier,avg(coverage) AS coverage,avg(tail_bias) AS tail_bias,
     sum(crps) AS total
  FROM grouped WHERE segment='all' GROUP BY ALL
)
SELECT panel,state,model,sites,events,round(crps,7) AS crps,round(mae,7) AS mae,
   round(timing,5) AS timing_min,round(brier,7) AS brier,round(coverage,7) AS coverage,
   round(tail_bias,5) AS tail_bias,
   round((sum(total) OVER(PARTITION BY panel,model)-total)/nullif(sum(sites) OVER(PARTITION BY panel,model)-sites,0),7) AS omit_crps
FROM by_state ORDER BY panel,state,model) TO 'states.csv' (HEADER);
COPY (SELECT * FROM intervals ORDER BY panel,days,weight,control,model) TO 'intervals.csv' (HEADER);
CREATE TABLE checks AS
WITH cases AS (SELECT * FROM totals WHERE segment='all'),
 paired AS (
 SELECT a.panel,a.weight,100*(1-a.crps/nullif(u.crps,0)) AS gain,
   a.brier<=u.brier AS brier_ok,abs(a.tail_bias)<=abs(u.tail_bias) AS tail_ok,
   abs(a.coverage-0.9)<=abs(u.coverage-0.9)+0.01 AS coverage_ok
 FROM cases a JOIN cases u USING(panel,weight)
 WHERE a.model='multi' AND u.model='uniform')
SELECT a.panel,a.gain AS site_gain_pct,p.gain AS pooled_gain_pct,i.low_pct,i.high_pct,
  a.gain>=5 AS gain_ok,i.low_pct>0 AS interval_ok,p.gain>=0 AS pooled_ok,
  a.brier_ok,a.tail_ok,a.coverage_ok
 FROM paired a JOIN paired p USING(panel) JOIN intervals i ON a.panel=i.panel
 WHERE a.weight='site' AND p.weight='pooled' AND i.days=7 AND i.weight='site'
 AND i.model='multi' AND i.control='uniform';
SELECT IF(count(*)=5 AND count(DISTINCT panel)=5 AND (SELECT count(*) FROM intervals)=60,
 'pass',error('missing interval')) AS decisions FROM checks;
COPY (SELECT *,CASE WHEN tail_ok IS NULL OR gain_ok IS NULL OR pooled_ok IS NULL THEN 'inconclusive'
 WHEN gain_ok AND interval_ok AND pooled_ok AND brier_ok AND tail_ok AND coverage_ok THEN 'pass'
 ELSE 'fail' END AS decision FROM checks ORDER BY panel) TO 'decisions.csv' (HEADER);
