-- Compare the three models on the same keys. Keep I3 as an external check.
.bail on
SET threads=1;
-- The replay checks this station inventory against the package pins first.
CREATE MACRO supported() AS (SELECT sum("both") FROM 'inventory.csv');
CREATE VIEW forecasts AS SELECT * FROM 'draws.parquet';
CREATE TABLE scores AS SELECT * FROM 'scores.parquet';
WITH control AS (
 SELECT * EXCLUDE(model) FROM 'baseline.parquet' WHERE model='multi'
 EXCEPT ALL SELECT * EXCLUDE(model) FROM scores WHERE model='rain'
)
SELECT IF((SELECT count(*) FROM scores)=95454 AND (SELECT count(DISTINCT (key,model)) FROM scores)=95454
    AND count(*)=0,'pass',error('I3 changed')) AS control FROM control;

SELECT IF(count(*)=31818 AND count(DISTINCT key)=31818 AND
    countif((level=2 AND dp1 IS NOT NULL AND t IS NOT NULL)
        OR (level=1 AND dp1 IS NULL AND t IS NOT NULL)
        OR (level=0 AND t IS NULL))=31818
    AND countif(t IS NOT NULL)=(SELECT sum(local) FROM 'inventory.csv') AND countif(level=2)=supported()
    AND countif(dp1 IS NOT NULL)=(SELECT sum(pressure) FROM 'inventory.csv')
    AND countif(km>100 OR td>t+1e-8 OR vpd< -1e-8)=0,'pass',error('feature support')) AS support
FROM forecasts JOIN 'weather.parquet' USING(key);

-- A fallback must match all 256 summaries plus the first whole trajectory.
SELECT IF(count(*)=31818-supported() AND countif(
  list_transform(range(256), lambda j:f.summaries[8*j+1:8*j+4])=
  list_transform(range(256), lambda j:f.summaries[8*j+5:8*j+8])
  AND f.first[:len(f.first)//2]=f.first[len(f.first)//2+1:]
  AND (level=1 OR (
    list_transform(range(256), lambda j:f.summaries[8*j+5:8*j+8])=
    list_transform(range(256), lambda j:r.summaries[8*j+5:8*j+8])
    AND f.first[len(f.first)//2+1:]=r.first[len(r.first)//2+1:]))
  )=31818-supported(),'pass',error('fallback')) AS fallback
FROM forecasts f JOIN 'rain.parquet' r USING(key) WHERE level<2;

COPY (SELECT level,count(*) AS events,round(avg(local_ess),4) AS local_ess,
 round(avg(pressure_ess),4) AS pressure_ess,round(median(km),2) AS median_km,
 round(max(km),2) AS max_km
 FROM forecasts JOIN 'weather.parquet' USING(key) GROUP BY level ORDER BY level)
 TO 'support.csv' (HEADER);
CREATE TABLE panels AS
SELECT s.*,unnest(['all',if(h100>=1000,'h>=10',if(h100<=100,'h<=1','1<h<10')),
   if(p30_100>h100,'ratio>2','ratio<=2'),
   CASE level WHEN 2 THEN 'joint' WHEN 1 THEN 'local_only' ELSE 'rain_only' END,
   if(level>0,'local_available',NULL)]) AS segment
FROM scores s JOIN forecasts USING(key);
CREATE TABLE groups AS SELECT * FROM panels WHERE segment IS NOT NULL;

CREATE TABLE grouped AS
SELECT model,segment,station,state,count(*) AS events,countif(p30_100>1400) AS tail,
       avg(bias) FILTER (WHERE p30_100>1400) AS tail_bias,
       avg(COLUMNS('^(crps|mae|bias|coverage|width|brier|timing|nearest|wet_mae|wet_bias|concentration|alignment)$'))
FROM groups GROUP BY ALL;
CREATE VIEW totals AS
 SELECT 'site' AS weight,model,segment,count(*) AS sites,sum(events) AS events,sum(tail) AS tail,
 count(tail_bias) AS tail_sites,avg(tail_bias) AS tail_bias,
 avg(COLUMNS('^(crps|mae|bias|coverage|width|brier|timing|nearest|wet_mae|wet_bias|concentration|alignment)$'))
 FROM grouped GROUP BY ALL
 UNION ALL
 SELECT 'pooled',model,segment,count(DISTINCT station),count(*),countif(p30_100>1400),
 count(DISTINCT station) FILTER (WHERE p30_100>1400),avg(bias) FILTER (WHERE p30_100>1400),
 avg(COLUMNS('^(crps|mae|bias|coverage|width|brier|timing|nearest|wet_mae|wet_bias|concentration|alignment)$'))
 FROM groups GROUP BY ALL;
COPY (SELECT weight,model,segment,sites,events,tail,tail_sites,
      round(COLUMNS(* EXCLUDE(weight,model,segment,sites,events,tail,tail_sites)),7)
      FROM totals ORDER BY segment,weight,model) TO 'metrics.csv' (HEADER);
COPY (WITH by_state AS (
  SELECT state,model,count(*) AS sites,sum(events) AS events,avg(crps) AS crps,avg(mae) AS mae,
     avg(timing) AS timing,avg(brier) AS brier,avg(coverage) AS coverage,avg(tail_bias) AS tail_bias,
     sum(crps) AS total
  FROM grouped WHERE segment='all' GROUP BY ALL
)
SELECT state,model,sites,events,round(crps,7) AS crps,round(mae,7) AS mae,
   round(timing,5) AS timing_min,round(brier,7) AS brier,round(coverage,7) AS coverage,
   round(tail_bias,5) AS tail_bias,
   round((sum(total) OVER(PARTITION BY model)-total)/(118-sites),7) AS omit_crps
FROM by_state ORDER BY state,model) TO 'states.csv' (HEADER);
COPY (SELECT model,round(100*(1-crps/u),6) AS site_gain_pct,
    round(100*(1-mae/m),6) AS site_mae_gain_pct FROM (
 SELECT model,crps,mae,max(crps) FILTER(model='rain') OVER() AS u,
 max(mae) FILTER(model='rain') OVER() AS m
 FROM totals WHERE segment='all' AND weight='site'
) ORDER BY model) TO 'gain.csv' (HEADER);
