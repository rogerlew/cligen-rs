-- Run in the output directory alongside ../stage. No other splits.
.bail on
SET threads=1;
CREATE TABLE scores AS SELECT * FROM 'scores.parquet';
CREATE TABLE targets AS
WITH src AS (
 SELECT parse_filename(filename,true) station, start_hour, depth
 FROM read_parquet('../stage/hourly/*.parquet',filename=true)
)
SELECT station,state,lat,lon,start_hour,depth,
       (cast(substr(station,3) AS BIGINT)<<32)+start_hour AS key,
       row_number() OVER (ORDER BY station,start_hour)-1 AS id
FROM src JOIN '../stage/us.csv' USING(station);
CREATE TABLE truth AS SELECT parse_filename(filename,true) station, start_hour, p30,p60,first30_min
FROM read_parquet('../stage/reference/*.parquet',filename=true);
SELECT IF(count(*)=31818 AND count(DISTINCT key)=31818 AND count(DISTINCT state)=36
          AND count(DISTINCT station)=118 AND quantile_disc(p30,0.95)=1400 AND countif(p30>1400)=1588
          AND sum(len(depth))=591043,'pass',error('calendar')) AS preflight
FROM targets JOIN truth USING(station,start_hour);

-- Independent state-wide distance check using spherical cosine distances.
CREATE TABLE sites AS SELECT DISTINCT state,station,lat,lon FROM targets;
CREATE TABLE permitted AS
SELECT a.state,b.station
FROM sites a CROSS JOIN sites b WHERE a.state!=b.state
GROUP BY ALL HAVING min(6371*acos(least(1,sin(radians(a.lat))*sin(radians(b.lat))
    +cos(radians(a.lat))*cos(radians(b.lat))*cos(radians(a.lon-b.lon)))))>=150;
WITH pairs AS (SELECT key, unnest(donors) AS id FROM 'neighbors.parquet')
SELECT IF(count(*)=31818*64 AND countif(p.station IS NULL)=0 AND
          bool_and(d.start_hour+len(d.depth)+168<=q.start_hour
             OR q.start_hour+len(q.depth)+168<=d.start_hour),'pass',error('fold leak')) AS exclusions
FROM pairs m JOIN targets q ON q.key=m.key JOIN targets d ON d.id=m.id
LEFT JOIN permitted p ON q.state=p.state AND d.station=p.station;

WITH members AS (
 SELECT key,depth,first,len(depth)*12 AS n,summaries FROM 'draws.parquet' JOIN targets USING(key)
)
SELECT IF(count(*)=31818 AND count(DISTINCT key)=31818 AND
    countif(len(summaries)=2048 AND len(first)=2*n AND list_min(first)>=0 AND
        list_transform(range(2*len(depth)), lambda i:list_sum(first[i*12+1:i*12+12])//720)
            =list_concat(depth,depth) AND
        list_transform(range(2*len(depth)), lambda i:list_sum(first[i*12+1:i*12+12])%720)
            =repeat([0],2*len(depth)))=31818,'pass',error('allocation')) AS first_members
FROM members;
SELECT IF(count(*)=95454 AND count(DISTINCT (key,model))=95454 AND countif(
    s.station=t.station AND s.state=t.state AND h100=list_max(depth) AND p30_100=p30 AND p60_100=p60
    AND crps>=0 AND (model!='uniform' OR (abs(crps-(2*p30-h100)/100.)<1e-9
      AND abs(mae-crps)<1e-9 AND abs(bias+mae)<1e-9 AND width=0)))=95454,
    'pass',error('score audit')) AS scores
FROM scores s JOIN targets t USING(key) JOIN truth v ON t.station=v.station AND t.start_hour=v.start_hour;

CREATE VIEW groups AS
 SELECT *, 'all' AS segment FROM scores
 UNION ALL SELECT *,CASE WHEN h100<=100 THEN 'h<=1' WHEN h100<1000 THEN '1<h<10' ELSE 'h>=10' END FROM scores
 UNION ALL SELECT *,CASE WHEN p30_100>h100 THEN 'ratio>2' ELSE 'ratio<=2' END FROM scores;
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
 SELECT model,crps,mae,max(crps) FILTER(model='uniform') OVER() AS u,
 max(mae) FILTER(model='uniform') OVER() AS m
 FROM totals WHERE segment='all' AND weight='site'
) ORDER BY model) TO 'gain.csv' (HEADER);
-- Observed development ambiguity, descriptive only.
COPY (WITH patterns AS (
 SELECT depth,count(*) AS n,max(p30)-min(p30) AS spread,
        max(first30_min)-min(first30_min) AS timing_spread
 FROM targets JOIN truth USING(station,start_hour) GROUP BY depth
)
SELECT count(*) AS sequences,countif(n>1) AS repeated,sum(n) FILTER(n>1) AS repeated_events,
 countif(spread>0) AS different_depths,sum(n) FILTER(spread>0) AS events_different_depths,
 countif(timing_spread>0) AS different_starts,max(spread)/50. AS max_i30_spread
FROM patterns) TO 'ambiguity.csv' (HEADER);
COPY (SELECT count(*) AS events,countif(p60_100>h100) AS shifted,
   countif(p30_100>h100) AS ratio_over_two,
   countif(p30_100>h100 AND p30_100>1400) AS tail_over_two,
   round(avg(2*p30_100/h100),6) AS mean_ratio,
   round(avg(2*p30_100/p60_100),6) AS mean_concentration,
   round(avg(p60_100/h100),6) AS mean_alignment
   FROM scores WHERE model='multi') TO 'clock.csv' (HEADER);
