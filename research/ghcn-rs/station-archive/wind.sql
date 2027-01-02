.bail on
-- Reuse the development wind audit on simultaneous reports. Record variable
-- speeds separately, without assigning them a bearing or calling them calm.
CREATE TEMP VIEW pairs AS FROM 'pairs/*.parquet';
SET VARIABLE reports=(SELECT list(path ORDER BY station,year) FROM 'reports.csv');
CREATE TEMP TABLE matched AS
 WITH r AS (
 SELECT station,CAST(DATE AS TIMESTAMP) AS stamp,
 date_diff('hour',TIMESTAMP '1980-01-01',stamp+INTERVAL '30 minutes') AS hr,
 wind_speed AS speed,if(wind_speed=0,0,try_cast(wind_direction AS DOUBLE)) AS bearing,
 wind_speed_source_code src,wind_speed_source_station_id AS alias,
 wind_speed_report_type report
 FROM read_parquet(getvariable('reports'))
 WHERE wind_speed_report_type IN ('FM15','FM16') AND wind_speed_report_type=wind_direction_report_type
 AND wind_speed_source_code IN ('343','220','223') AND wind_speed_source_code=wind_direction_source_code
 AND wind_speed_source_station_id=wind_direction_source_station_id AND wind_speed_source_station_id<>''
 AND ((wind_speed_measurement_code='N' AND wind_direction_measurement_code='N') OR (wind_speed=0 AND wind_speed_measurement_code='C'))
 AND (wind_speed_quality_code IS NULL OR wind_speed_quality_code IN ('1','5'))
 AND (wind_speed=0 OR wind_direction_quality_code IS NULL OR wind_direction_quality_code IN ('1','5'))
 AND (wind_speed=0 OR try_cast(wind_direction AS DOUBLE)>0)
 AND abs(date_diff('second',date_trunc('hour',stamp+INTERVAL '30 minutes'),stamp))<=600
 )
 SELECT p.*,src,alias,report FROM pairs p JOIN r USING(station,hr,speed,bearing)
 QUALIFY row_number() OVER (PARTITION BY p.station,p.hr ORDER BY stamp DESC,src,alias,report)=1;
SELECT if(count(*)=0,'ok',error('shared source station')) AS aliases FROM (SELECT src,alias FROM matched GROUP BY ALL HAVING count(distinct station)>1);
COPY (SELECT station,hr::INT hr,speed,bearing,src,report FROM matched ORDER BY station,hr)
 TO 'matched.parquet' (FORMAT PARQUET,COMPRESSION ZSTD);
-- Count variable reports, including duplicates within an hour, separately
-- from accepted vectors. They are a diagnostic only.
COPY (
 WITH r AS (SELECT station,CAST(DATE AS TIMESTAMP) AS stamp
  FROM read_parquet(getvariable('reports'))
  WHERE wind_speed_report_type IN ('FM15','FM16') AND wind_speed_measurement_code='V')
 SELECT station,month(stamp+interval '30 minutes'+offset_hours*INTERVAL 1 HOUR) AS m,count(*) AS variable_reports
 FROM r JOIN 'pilot.csv' USING(station)
 WHERE date_trunc('hour',stamp+INTERVAL '30 minutes')+offset_hours*INTERVAL 1 HOUR BETWEEN six_first AND six_last
 GROUP BY station,m ORDER BY station,m
) TO 'variable.parquet' (FORMAT PARQUET);
