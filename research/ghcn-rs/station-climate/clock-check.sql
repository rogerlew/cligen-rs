.bail on
SET threads=4;
SET VARIABLE files=(SELECT list('rain/'||station||'.parquet') FROM (SELECT DISTINCT station FROM 'reported.parquet'));
CREATE TEMP TABLE windows AS
 WITH a AS (SELECT station,source,cutoff,tenths,
 date_diff('hour',timestamp '1980-01-01',first_day::timestamp)+24*day_index-offset_hours AS midnight
 FROM 'reported.parquet' JOIN 'sites.csv' USING(station)),
 v AS (SELECT station,hr,if(rain_gap=0,round(obs_precip_mm*10)::INT,NULL) AS p FROM read_parquet(getvariable('files')))
 SELECT a.station,source,cutoff,tenths,midnight,
 sum(p) FILTER(hr>=midnight AND hr<midnight+24) AS standard,
 sum(p) FILTER(hr>=midnight+cutoff-24 AND hr<midnight+cutoff) AS shifted
 FROM a JOIN v ON a.station=v.station AND v.hr>=midnight-24 AND v.hr<midnight+48
 GROUP BY ALL HAVING count(p)=72;
COPY (WITH scored AS (SELECT station,source,cutoff,count(*) AS complete_triples,
 countif(tenths>0 OR shifted>0) AS wet,
 countif((tenths>0 OR shifted>0) AND abs(shifted-tenths)*10<=greatest(100,tenths)) AS matched,
 sum(abs(standard-tenths)-abs(shifted-tenths))/10. AS gain_mm
 FROM windows GROUP BY ALL)
 SELECT *,gain_mm>0 AND wet>=30 AND matched*5>=wet*4 AS pass FROM scored ORDER BY 1,2,3)
 TO '../artifacts/clock-support.csv' (HEADER);
SELECT IF(countif(pass)=0,'ok',error('clock eligibility')) FROM '../artifacts/clock-support.csv';
