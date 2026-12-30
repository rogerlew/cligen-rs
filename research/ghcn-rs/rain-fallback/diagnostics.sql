-- Read same-ID daily availability only after the predictions are scored.
CREATE TABLE unavailable AS
SELECT station,date_trunc('month',dt)::DATE AS dt_month,countif(pass) AS controls
FROM visible LEFT JOIN daily USING(station,dt) LEFT JOIN alignment USING(station,source) GROUP BY 1,2;
CREATE TABLE cases AS SELECT s.cohort,r.*,u.controls FROM 'scores/*.parquet' r JOIN sites s USING(station)
 JOIN unavailable u ON u.station=r.station AND u.dt_month=r.month::DATE
 WHERE r.fit AND r.observed=r.days*24 AND r.gap=30;
COPY (SELECT cohort,model,count(DISTINCT station) AS stations,count(*) AS months,
 round(avg(abs(depth-actual)),3) AS mm,round(avg(abs(wet-rainy)),3) AS wet_days,
 round(avg(abs(high-peak)),3) AS peak_mmh,round(sum(ae)/sum(hours),6) AS hourly_mae
 FROM cases WHERE controls=0 GROUP BY ALL ORDER BY 1,2)
 TO '../../artifacts/@RUN@-unavailable.csv' (HEADER);
COPY (WITH per_site AS (
 SELECT cohort,station,model,count(*) AS n,avg(abs(depth-actual)) AS mm,avg(abs(wet-rainy)) AS wet_days,
 avg(abs(high-peak)) AS rate FROM cases GROUP BY ALL)
 SELECT a.cohort,a.model,b.model AS baseline,count(*) AS stations,
 countif(a.mm<b.mm) AS lower_depth,countif(a.wet_days<b.wet_days) AS lower_wet_days,
 countif(a.rate<b.rate) AS lower_peak,round(median(a.mm-b.mm),3) AS median_change_mm,
 round(median(a.wet_days-b.wet_days),3) AS median_change_days,round(median(a.rate-b.rate),3) AS median_change_peak
 FROM per_site a JOIN per_site b USING(cohort,station) WHERE a.model IN ('F4','F6')
 AND b.model IN ('F0','F1') GROUP BY ALL ORDER BY 1,2,3) TO '../../artifacts/@RUN@-stations.csv' (HEADER);
COPY (FROM cases ORDER BY station,month,model) TO 'cases.parquet' (FORMAT parquet);
