CREATE TABLE sites AS SELECT station,left(station,3) AS network,blocks,sparse FROM 'sites.csv' JOIN 'fits.csv' USING(station);
SELECT IF(count(*)=349 AND count(DISTINCT station)=349 AND sum(blocks)=if('@SET@'='dev',124487,if('@SET@'='midnight',72652,181610)),'ok',error('roster')) FROM sites;
COPY (SELECT network,count(*) AS stations,sum(blocks) AS blocks,sum(sparse) AS sparse,countif(sparse>0) AS affected
 FROM sites GROUP BY ALL ORDER BY 1) TO '../../artifacts/@SET@-support.csv' (HEADER);
CREATE TABLE d AS SELECT network,r.* FROM 'scores/*.parquet' r JOIN sites USING(station);
SELECT IF(count(DISTINCT (station,model,start))=count(*) AND count(DISTINCT station)=349
 AND count(*)=7*if('@SET@'='dev',116641,if('@SET@'='midnight',67535,169430)) AND countif(dates>1+midnight::INT)=0,'ok',error('score support')) FROM d;
CREATE VIEW errors AS SELECT network,midnight,gap,model,count(*) AS blocks,sum(dates) AS days,
 sum(ae)/sum(gap) AS hourly_mae,avg(abs(depth-actual)) AS block_mae,
 sum(day_peak_ae)/sum(dates) AS daily_peak_mae,sum(day_depth_ae)/sum(dates) AS daily_depth_mae,
 avg(abs(high-peak)) AS hidden_peak_mae,avg(high-peak) AS hidden_peak_bias,
 100*(sum(depth)/sum(actual)-1) AS pct_bias,countif(actual>0) AS wet,countif(depth>0 AND actual=0) AS false_wet,
 countif(depth=0 AND actual>0) AS missed_wet
 FROM d GROUP BY ALL;
COPY (SELECT * EXCLUDE(hourly_mae,block_mae,daily_peak_mae,daily_depth_mae,hidden_peak_mae,hidden_peak_bias,pct_bias),
 round(COLUMNS('.*(mae|bias)$'),6) FROM errors ORDER BY 1,2,3,4) TO '../../artifacts/@SET@-errors.csv' (HEADER);
COPY (WITH ratios AS (
 SELECT c.model,avg(c.hourly_mae/f.hourly_mae) AS hours,avg(c.block_mae/f.block_mae) AS depth,
 avg(c.daily_peak_mae/f.daily_peak_mae) AS peak FROM errors c JOIN errors f USING(network,midnight,gap)
 WHERE NOT c.midnight AND f.model='F0' GROUP BY ALL HAVING count(*)=6)
 SELECT model,round(hours,6) AS hourly,round(depth,6) AS block_depth,round(peak,6) AS daily_peak,
 round((hours+depth+peak)/3,6) AS ratio FROM ratios ORDER BY ratio,model) TO '../../artifacts/@SET@-ratios.csv' (HEADER);
COPY (SELECT network,midnight,model,peak>10 AS heavy,count(*) AS blocks,round(avg(peak),5) AS observed_peak,
 round(avg(high),5) AS predicted_peak,round(avg(abs(high-peak)),5) AS peak_mae,round(avg(high-peak),5) AS peak_bias
 FROM d GROUP BY ALL ORDER BY 1,2,4,3) TO '../../artifacts/@SET@-peaks.csv' (HEADER);
COPY (SELECT coalesce(network,'all') AS cohort,midnight,coalesce(boundary,'all') AS context,model,count(*) AS blocks,
 sum(gap) AS hours,sum(dates) AS days,countif(actual>0) AS wet,countif(depth>0 AND actual=0) AS false_wet,
 countif(depth=0 AND actual>0) AS missed_wet,round(sum(ae)/sum(gap),6) AS hourly_mae,
 round(avg(abs(depth-actual)),6) AS block_mae,round(sum(day_peak_ae)/sum(dates),6) AS daily_peak_mae,
 round(sum(day_depth_ae)/sum(dates),6) AS daily_depth_mae,round(100*(sum(depth)/sum(actual)-1),3) AS pct_bias,
 round(sum(actual),3) AS actual_mm,round(sum(depth),3) AS predicted_mm
 FROM d GROUP BY GROUPING SETS ((midnight,boundary,model),(midnight,model),(network,midnight,model))
 ORDER BY 1,2,3,4) TO '../../artifacts/@SET@-context.csv' (HEADER);
COPY (SELECT network,station,midnight,model,sum(ae ORDER BY start)/sum(gap) AS hourly_mae,
 avg(abs(depth-actual) ORDER BY start) AS block_mae,sum(day_peak_ae ORDER BY start)/sum(dates) AS daily_peak_mae
 FROM d GROUP BY ALL HAVING sum(dates)>0 ORDER BY 1,2,3,4) TO 'per-site.csv' (HEADER);
COPY (SELECT midnight,model,CASE WHEN peak=0 THEN 'dry' WHEN peak<=1 THEN 'light' WHEN peak<=10 THEN 'middle' ELSE 'heavy' END AS intensity,
 count(*) AS blocks,round(sum(actual),3) AS reported_mm,round(sum(depth),3) AS predicted_mm,
 round(sum(depth-actual),3) AS difference_mm,round(avg(peak),5) AS observed_max,round(avg(high),5) AS predicted_max
 FROM d GROUP BY ALL ORDER BY 1,3,2) TO '../../artifacts/@SET@-balance.csv' (HEADER);
