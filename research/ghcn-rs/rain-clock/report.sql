CREATE TABLE sites AS SELECT station,left(station,3) AS network,offset_hours FROM 'sites.csv';
CREATE TABLE fits AS SELECT network,f.* FROM 'fits.csv' f JOIN sites USING(station);
SELECT IF(count(*)=349*3*24 AND count(DISTINCT(station,gap,local_hour))=count(*) AND sum(blocks)=91421
 AND bool_and(c5 BETWEEN 0.5 AND 2 AND c7 BETWEEN 0.5 AND 2 AND c8 BETWEEN 0.5 AND 2
 AND (fitted7 OR c5=c7) AND (fitted8 OR c5=c8)),'ok',error('fit support')) FROM fits;
COPY (SELECT network,gap,local_hour+gap>24 AS midnight,sum(blocks) AS intended,
 sum(if(fitted7,blocks,0)) AS used7,sum(if(fitted8,blocks,0)) AS used8,
 round(median(c5),5) AS median_c5,round(median(c7),5) AS median_c7,round(median(c8),5) AS median_c8
 FROM fits GROUP BY ALL ORDER BY 1,2,3) TO '../artifacts/fits.csv' (HEADER);
CREATE TABLE d AS SELECT network,(start+offset_hours)%24 AS local_hour,r.* FROM 'scores/*.parquet' r JOIN sites USING(station);
SELECT IF(count(DISTINCT (station,model,start))=count(*) AND count(DISTINCT station)=349
 AND count(*)=6*85418 AND bool_and(dates<=1+midnight::INT AND midnight=(local_hour+gap>24)),'ok',error('score support')) FROM d;
WITH paired AS (SELECT station,start,gap,local_hour,max(depth) FILTER(model='C3') AS base,
 max(depth) FILTER(model='C5') AS p5,max(depth) FILTER(model='C7') AS p7,max(depth) FILTER(model='C8') AS p8
 FROM d GROUP BY ALL)
 SELECT IF(count(*)=85418 AND bool_and(abs(p5-c5*base)<1e-9 AND abs(p7-c7*base)<1e-9
 AND abs(p8-c8*base)<1e-9 AND (base>0)=(p7>0) AND (base>0)=(p8>0)),'ok',error('changed depth or occurrence'))
 FROM paired JOIN fits USING(station,gap,local_hour);
CREATE VIEW errors AS SELECT network,midnight,gap,model,count(*) AS blocks,sum(dates) AS days,
 sum(ae)/sum(gap) AS hourly_mae,avg(abs(depth-actual)) AS block_mae,
 sum(day_peak_ae)/sum(dates) AS daily_peak_mae,sum(day_depth_ae)/sum(dates) AS daily_depth_mae,
 avg(abs(high-peak)) AS hidden_peak_mae,avg(high-peak) AS hidden_peak_bias,
 100*(sum(depth)/sum(actual)-1) AS pct_bias,countif(actual>0) AS wet,countif(depth>0 AND actual=0) AS false_wet,
 countif(depth=0 AND actual>0) AS missed_wet
 FROM d GROUP BY ALL;
COPY (SELECT * EXCLUDE(hourly_mae,block_mae,daily_peak_mae,daily_depth_mae,hidden_peak_mae,hidden_peak_bias,pct_bias),
 round(COLUMNS('.*(mae|bias)$'),6) FROM errors ORDER BY 1,2,3,4) TO '../artifacts/errors.csv' (HEADER);
COPY (SELECT coalesce(network,'all') AS cohort,midnight,coalesce(boundary,'all') AS context,model,count(*) AS blocks,
 sum(gap) AS hours,sum(dates) AS days,countif(actual>0) AS wet,countif(depth>0 AND actual=0) AS false_wet,
 countif(depth=0 AND actual>0) AS missed_wet,round(sum(ae)/sum(gap),6) AS hourly_mae,
 round(avg(abs(depth-actual)),6) AS block_mae,round(sum(day_peak_ae)/sum(dates),6) AS daily_peak_mae,
 round(sum(day_depth_ae)/sum(dates),6) AS daily_depth_mae,round(100*(sum(depth)/sum(actual)-1),3) AS pct_bias,
 round(sum(actual),3) AS actual_mm,round(sum(depth),3) AS predicted_mm
 FROM d GROUP BY GROUPING SETS ((midnight,boundary,model),(midnight,model),(network,midnight,model))
 ORDER BY 1,2,3,4) TO '../artifacts/context.csv' (HEADER);
COPY (SELECT midnight,model,CASE WHEN peak=0 THEN 'dry' WHEN peak<=1 THEN 'light' WHEN peak<=10 THEN 'middle' ELSE 'heavy' END AS intensity,
 count(*) AS blocks,round(sum(actual),3) AS reported_mm,round(sum(depth),3) AS predicted_mm,
 round(sum(depth-actual),3) AS difference_mm,round(avg(peak),5) AS observed_max,round(avg(high),5) AS predicted_max
 FROM d GROUP BY ALL ORDER BY 1,3,2) TO '../artifacts/balance.csv' (HEADER);
COPY (SELECT model,count(*) AS blocks,sum(gap) AS hours,sum(dates) AS days,countif(actual>0) AS wet,
 countif(depth>0 AND actual=0) AS false_wet,countif(depth=0 AND actual>0) AS missed_wet,
 round(sum(ae)/sum(gap),6) AS hourly_mae,round(avg(abs(depth-actual)),6) AS block_mae,
 round(sum(day_peak_ae)/sum(dates),6) AS daily_peak_mae,round(100*(sum(depth)/sum(actual)-1),4) AS pct_bias,
 countif(peak>10) AS heavy,round(avg(peak) FILTER(peak>10),5) AS reported_heavy,
 round(avg(high) FILTER(peak>10),5) AS estimated_heavy,round(avg(abs(high-peak)) FILTER(peak>10),5) AS heavy_mae
 FROM d GROUP BY ALL ORDER BY 1) TO '../artifacts/summary.csv' (HEADER);
CREATE TABLE per_site AS SELECT network,station,model,
 abs(sum(depth-actual ORDER BY start))/sum(gap) AS imbalance,
 sum(ae ORDER BY start)/sum(gap) AS hourly_mae,avg(abs(depth-actual) ORDER BY start) AS block_mae,
 sum(day_peak_ae ORDER BY start)/sum(dates) AS daily_peak_mae
 FROM d GROUP BY ALL;
SELECT IF(count(*)=349*6 AND countif(daily_peak_mae IS NULL)=0,'ok',error('paired stations')) FROM per_site;
COPY (FROM per_site ORDER BY 1,2,3) TO 'per-site.csv' (HEADER);
COPY (SELECT coalesce(network,'all') AS cohort,model,count(*) AS stations,
 round(avg(imbalance),6) AS mean_imbalance,round(median(imbalance),6) AS median_imbalance,
 round(avg(hourly_mae),6) AS hourly_mae,round(avg(block_mae),6) AS block_mae,round(avg(daily_peak_mae),6) AS peak_mae
 FROM per_site GROUP BY GROUPING SETS ((network,model),(model)) ORDER BY 1,2) TO '../artifacts/stations.csv' (HEADER);
-- Exploratory diagnostic of sensitivity to one station in each time stratum.
COPY (WITH by_station AS (
 SELECT network,midnight,station,model,sum(actual) AS obs,sum(depth-actual) AS err,sum(gap) AS hours
 FROM d WHERE model IN ('C3','C5','C7','C8') GROUP BY ALL
), omitted AS (
 SELECT *,sum(obs) OVER w-obs AS others_obs,sum(err) OVER w-err AS others_err
 FROM by_station WINDOW w AS (PARTITION BY network,midnight,model)
)
SELECT network,midnight,model,count(*) AS stations,countif(err<0) AS low,
 round(avg(abs(err)/hours),6) AS mean_imbalance,
 round(100*min(others_err/others_obs),3) AS min_omitted_bias_pct,
 round(100*max(others_err/others_obs),3) AS max_omitted_bias_pct
 FROM omitted GROUP BY ALL ORDER BY 1,2,3) TO '../artifacts/omissions.csv' (HEADER);
COPY (SELECT network,station,midnight,model,sum(actual ORDER BY start) AS obs,sum(depth-actual ORDER BY start) AS err,
 sum(gap) AS hours FROM d WHERE model IN ('C3','C5','C7','C8') GROUP BY ALL ORDER BY 1,2,3,4)
 TO 'bias.csv' (HEADER);
COPY (SELECT network,local_hour,gap,model,count(*) AS blocks,round(sum(actual),4) AS observed_mm,
 round(sum(depth),4) AS predicted_mm,round(avg(abs(depth-actual)),5) AS depth_mae
 FROM d WHERE model IN ('C5','C7','C8') GROUP BY ALL ORDER BY 1,3,2,4)
 TO '../artifacts/start-hour.csv' (HEADER);
