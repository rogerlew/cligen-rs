CREATE TABLE r AS SELECT * FROM 'scores/*.parquet' JOIN 'sites.csv' USING(station);
SELECT IF(count(DISTINCT station)=1077 AND count(DISTINCT(station,month,model))=count(*)
 AND countif(observed>days*24 OR hours>observed)=0,'ok',error('score keys')) FROM r;
CREATE TABLE m AS FROM r WHERE days*24=observed AND gap=30 AND fit;
COPY (WITH stats AS (
 SELECT cohort,model,count(DISTINCT station) AS stations,count(*) AS months,
 avg(abs(depth-actual)) AS mm,avg(abs(wet-rainy)) AS wet_days,avg(abs(high-peak)) AS peak_mmh,
 avg(depth-actual) AS bias_mm,avg(wet-rainy) AS bias_days,avg(high-peak) AS bias_peak,
 countif(peak>10) AS heavy,avg(high-peak) FILTER(peak>10) AS heavy_bias,
 avg(abs(high-peak)) FILTER(peak>10) AS heavy_mae
 FROM m GROUP BY 1,2)
 SELECT a.cohort,a.model,a.stations,a.months,round(a.mm,3) AS mm,round(a.wet_days,3) AS wet_days,
 round(a.peak_mmh,3) AS peak_mmh,round(a.bias_mm,3) AS bias_mm,round(a.bias_days,3) AS bias_days,
 round(a.bias_peak,3) AS bias_peak,a.heavy,round(a.heavy_bias,3) AS heavy_bias,round(a.heavy_mae,3) AS heavy_mae,
 round(a.mm/b.mm+a.wet_days/b.wet_days+a.peak_mmh/b.peak_mmh,9) AS score
 FROM stats a JOIN stats b ON a.cohort=b.cohort AND b.model='F0' ORDER BY 1,2)
 TO '../../artifacts/@RUN@-months.csv' (HEADER);
COPY (SELECT cohort,fit,model,gap,count(DISTINCT station) AS targets,sum(hours) AS hours,sum(complete) AS days,
 round(sum(ae)/sum(hours),6) AS hourly_mae,round(sum(daily_ae)/nullif(sum(complete),0),5) AS daily_mae
 FROM r WHERE hours>0 GROUP BY ALL ORDER BY 1,2,3,4) TO '../../artifacts/@RUN@-hidden.csv' (HEADER);
COPY (SELECT cohort,fit,count(DISTINCT station) AS stations,count(DISTINCT station) FILTER(days*24=observed AND gap=30) AS tested,
 sum(hours) AS hours,sum(complete) AS days FROM r WHERE model='F0' GROUP BY ALL ORDER BY 1,2)
 TO '../../artifacts/@RUN@-roster.csv' (HEADER);
