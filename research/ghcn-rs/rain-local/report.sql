CREATE TABLE sites AS SELECT station,left(station,3) AS network FROM 'sites.csv';
CREATE TABLE fits AS SELECT network,f.* FROM 'fits.csv' f JOIN sites USING(station);
SELECT IF(count(*)=1047 AND count(DISTINCT (station,gap))=1047 AND sum(blocks)=91385
 AND countif( NOT (gain BETWEEN 0 AND 1 AND l0 BETWEEN 0.5 AND 2 AND c5 BETWEEN 0.5 AND 2 AND c6 BETWEEN 0.5 AND 2))=0,'ok',error('fits')) FROM fits;
COPY (SELECT network,gap,count(*) AS stations,countif(supported) AS fitted,
 min(windows) AS min_windows,min(wet) AS min_wet,median(windows) AS median_windows,
 round(median(gain),5) AS median_gain,round(median(l0),5) AS median_l0,round(median(c5),5) AS median_c5,
 round(median(c6),5) AS median_c6,countif(c5 IN (0.5,2)) AS capped_c5,countif(c6 IN (0.5,2)) AS capped_c6
 FROM fits GROUP BY ALL ORDER BY 1,2) TO '../artifacts/fits.csv' (HEADER);
CREATE TABLE d AS SELECT network,r.* FROM 'scores/*.parquet' r JOIN sites USING(station);
SELECT IF(count(DISTINCT (station,model,start))=count(*) AND count(DISTINCT station)=349
 AND count(*)=6*85362 AND countif(dates>1+midnight::INT)=0 AND countif(model='C5' AND depth>0)
 =countif(model='C3' AND depth>0),'ok',error('score support')) FROM d;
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
 FROM d WHERE model IN ('C3','C5') GROUP BY ALL
), omitted AS (
 SELECT *,sum(obs) OVER w-obs AS others_obs,sum(err) OVER w-err AS others_err
 FROM by_station WINDOW w AS (PARTITION BY network,midnight,model)
)
SELECT network,midnight,model,count(*) AS stations,countif(err<0) AS low,
 round(avg(abs(err)/hours),6) AS mean_imbalance,
 round(100*min(others_err/others_obs),3) AS min_omitted_bias_pct,
 round(100*max(others_err/others_obs),3) AS max_omitted_bias_pct
 FROM omitted GROUP BY ALL ORDER BY 1,2,3) TO '../artifacts/omissions.csv' (HEADER);
