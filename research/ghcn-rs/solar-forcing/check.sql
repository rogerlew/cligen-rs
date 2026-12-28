SET threads=1;
CREATE TEMP TABLE emitted AS
 SELECT parse_filename(filename,true) station,string_split(filename,'/')[-2] AS fold,* EXCLUDE(filename)
 FROM read_parquet('outputs/*/*.parquet',filename=true);
SELECT if(count(*)=158*26304 AND count(distinct(station,hour))=count(*) AND count(distinct station)=158 AND
 countif(origin='forcing' AND isfinite(solar_energy) AND solar_energy>=0 AND hour BETWEEN 341888 AND 368191
 AND method=if(calibration_sites=0,'F0','F4') AND calibration_sites BETWEEN 0 AND 69)=count(*),
 'ok',error('transfer coverage')) AS coverage FROM emitted;
WITH earlier AS (
 SELECT parse_filename(filename,true) station,string_split(filename,'/')[-2] AS fold,hour,F4,historical_sites
 FROM read_parquet('runs/10/*/*/*.parquet',filename=true)
)
SELECT if(count(*)=124*26304 AND countif(solar_energy=3600*F4 AND calibration_sites=historical_sites)=count(*),
 'ok',error('historical replay')) AS only_earlier FROM emitted JOIN earlier USING (station,fold,hour);
CREATE TEMP TABLE application AS
 SELECT station,hour,solar_energy,origin,method,calibration_sites,era FROM emitted
 JOIN (SELECT station,hour,era FROM operational UNION ALL
       SELECT station,hour,era FROM records JOIN sites USING(station) WHERE status='unmeasured' AND truth IS NULL)
 USING(station,hour) WHERE fold='apply';
SELECT if(count(*)=34*26304 AND count(distinct station)=34 AND count(distinct(station,hour))=count(*) AND
 countif(method='F0' AND solar_energy<>era*3600)=0,'ok',error('application')) AS applied FROM application;
COPY (SELECT station,count(*) AS n_hours,countif(method='F4') calibrated,
 countif(method='F0' AND era>0) grid_fallback,countif(method='F0' AND era=0) dark_or_zero,
 round(sum(solar_energy)/1e6,4) AS energy_mj_m2 FROM application GROUP BY station ORDER BY station)
 TO 'application.csv' (header);
-- Post-score deletion sensitivity changes the summaries only, never donor fitting.
COPY (SELECT scope,arm,count(*) sites,round(avg(mae),5) station_mae FROM 'dev-sites.csv'
 WHERE station NOT IN ('USW00004130','USW00004223') GROUP BY scope,arm ORDER BY scope,arm)
 TO 'sensitivity.csv' (header);
COPY (
 WITH dark AS (
 SELECT parse_filename(filename,true) station,hour,light FROM read_parquet('runs/10/dev/*/*.parquet',filename=true))
 SELECT station,count(*) dark_hours,countif(truth>30) above_30,round(avg(truth),4) mean_w_m2,max(truth) max_w_m2
 FROM records JOIN dark USING(station,hour) WHERE truth IS NOT NULL AND light=0
 GROUP BY station HAVING countif(truth>30)>0 ORDER BY station
) TO 'dark-audit.csv' (header);
