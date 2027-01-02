CREATE TABLE sites AS SELECT station,left(station,3) AS network,lo,hi,offset_hours,fit
 FROM 'sites.csv' JOIN 'fit.csv' USING(station);
SELECT IF(count(*)=698 AND countif(fit)=698 AND count(DISTINCT station)=698,'ok',error('fit support')) FROM sites;
CREATE TABLE d AS SELECT network,r.* EXCLUDE(date), DATE '1980-01-01'+r.date AS dt
 FROM 'scores/*.parquet' r JOIN sites USING(station);
SELECT IF(count(DISTINCT (station,model,dt))=count(*) AND count(DISTINCT station)=698
 AND sum(hidden)=4*7083792 AND countif(hidden>least(gap,24) OR known>24)=0,'ok',error('support')) FROM d;
CREATE TABLE m AS SELECT network,station,model,date_trunc('month',dt)::DATE AS mo,
 sum(actual ORDER BY dt) AS actual,sum(depth ORDER BY dt) AS depth,countif(actual>0) AS wet,
 countif(depth>0) AS predicted,max(peak) AS peak,max(high) AS high
 FROM d WHERE gap=30 GROUP BY ALL HAVING min(known)=24 AND count(*)=day(last_day(mo));
COPY (WITH errors AS (
 SELECT network,model,count(DISTINCT station) AS stations,count(*) AS months,avg(abs(depth-actual)) AS mm,
 avg(abs(predicted-wet)) AS days,avg(abs(high-peak)) AS rate,
 avg(depth-actual) AS depth_bias,avg(predicted-wet) AS wet_bias,avg(high-peak) AS peak_bias
 FROM m GROUP BY ALL)
 SELECT a.network,'F'||a.model AS model,a.stations,a.months,round(a.mm,4) AS depth_mm,
 round(a.days,4) AS wet_days,round(a.rate,4) AS peak_mmh,round(a.depth_bias,4) AS depth_bias,
 round(a.wet_bias,4) AS wet_bias,round(a.peak_bias,4) AS peak_bias,
 round(a.mm/b.mm+a.days/b.days+a.rate/b.rate,5) AS score
 FROM errors a JOIN errors b ON a.network=b.network AND b.model=0 ORDER BY 1,2)
 TO '../artifacts/months.csv' (HEADER);
COPY (SELECT network,'F'||model AS model,gap,count(DISTINCT station) AS stations,
 sum(hidden) AS known_hidden_hours,countif(hidden=least(gap,24)) AS full_blocks,countif(known=24) AS complete_days,
 round(sum(ae)/sum(hidden),6) AS hourly_mae,round(sum(ae) FILTER(hidden=least(gap,24))/sum(hidden) FILTER(hidden=least(gap,24)),6) AS full_block_hourly_mae,
 round(avg(abs(depth-actual)) FILTER(known=24),5) AS day_depth_mae,round(avg(abs(high-peak)) FILTER(known=24),5) AS day_peak_mae,
 round(avg(depth-actual) FILTER(known=24),5) AS day_bias
 FROM d WHERE hidden>0 GROUP BY ALL ORDER BY 1,3,2) TO '../artifacts/outages.csv' (HEADER);
COPY (SELECT network,'F'||model AS model,peak>10 AS heavy,count(*) AS months,
 round(avg(peak),4) AS observed_peak,round(avg(high),4) AS predicted_peak,
 round(avg(abs(high-peak)),4) AS peak_mae,round(avg(high-peak),4) AS peak_bias
 FROM m GROUP BY ALL ORDER BY 1,3,2) TO '../artifacts/peaks.csv' (HEADER);
COPY (SELECT network,station,model,count(*) AS months,
 avg(abs(depth-actual) ORDER BY mo) AS depth,avg(abs(predicted-wet) ORDER BY mo) AS wet,avg(abs(high-peak) ORDER BY mo) AS peak
 FROM m GROUP BY ALL ORDER BY 1,2,3) TO 'per-site.csv' (HEADER);
COPY (FROM m ORDER BY station,mo,model) TO 'months.parquet' (FORMAT parquet);
