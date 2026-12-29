.bail on
-- Post-fit checks only. No re-alignment or adjustment of selected methods.
SET threads=2;
SET memory_limit='1200MB';
CREATE TEMP TABLE sun AS SELECT sid,t,l0,light FROM 'external/*.parquet';
CREATE TEMP TABLE kept AS SELECT sid,t,watts FROM samples WHERE q=3 AND flags=0;
COPY (WITH shifts AS (
 SELECT sid,delta,count(*) AS hours,corr(watts,l0) AS r,avg(watts) AS sensor,avg(l0) AS grid
 FROM (SELECT sid,t+delta AS t,watts,delta FROM kept CROSS JOIN range(-2,3) d(delta))
 JOIN sun USING(sid,t) GROUP BY sid,delta)
 SELECT id,round(max(sensor) FILTER(delta=0),2) AS sensor,round(max(grid) FILTER(delta=0),2) AS era5,
 round(max(r) FILTER(delta=-2),4) AS minus2,round(max(r) FILTER(delta=-1),4) AS minus1,
 round(max(r) FILTER(delta=0),4) AS nominal,round(max(r) FILTER(delta=1),4) AS plus1,
 round(max(r) FILTER(delta=2),4) AS plus2,arg_max(delta,r ORDER BY abs(delta),delta) AS best
 FROM shifts JOIN stations USING(sid) GROUP BY id ORDER BY id) TO 'reports/lag.csv' (HEADER);
COPY (SELECT if(state='AK','AK','CONUS') AS region,potential_peers AS peers,count(*) AS sites,
 sum(end_h-start_h) AS hours FROM spatial_support JOIN stations USING(sid,id,kind) WHERE kind='modeled'
 GROUP BY ALL ORDER BY 1,2) TO 'reports/spatial.csv' (HEADER);
-- Compare cloud variability after subtracting each station/month/hour mean.
-- Positive lag compares the reported interval with a later grid interval.
CREATE TEMP TABLE anomalies AS
 WITH x AS (SELECT sid,t,l0,watts,month(TIMESTAMP '1980-01-01'+t*INTERVAL 1 HOUR) AS m FROM sun LEFT JOIN kept USING(sid,t))
 SELECT sid,t,watts-avg(watts) OVER slot AS y,l0-avg(l0) OVER slot AS g
 FROM x WINDOW slot AS (PARTITION BY sid,m,t%24);
COPY (WITH x AS (SELECT sid,t,y,g,lag(g,1) OVER w AS prev,lead(g,1) OVER w AS later,lead(g,2) OVER w AS later2
 FROM anomalies WINDOW w AS (PARTITION BY sid ORDER BY t))
 SELECT id,count(*) AS hours,round(corr(y,prev),5) AS minus1,round(corr(y,g),5) AS nominal,
 round(corr(y,later),5) AS plus1,round(corr(y,later2),5) AS plus2
 FROM x JOIN stations USING(sid) WHERE y IS NOT NULL AND prev IS NOT NULL AND later2 IS NOT NULL
 GROUP BY 1 ORDER BY 1) TO 'reports/cloud.csv' (HEADER);
COPY (SELECT id,round(12-lon/15+utc_offset,3) AS longitude_noon,
 round(weighted_avg(t%24+0.5,l0),3) AS era5,round(weighted_avg(t%24+0.5,watts),3) AS reported
 FROM kept JOIN sun USING(sid,t) JOIN stations USING(sid) GROUP BY ALL ORDER BY id)
 TO 'reports/centroid.csv' (HEADER);
