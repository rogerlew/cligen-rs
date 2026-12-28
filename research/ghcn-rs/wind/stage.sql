-- Only visible development pairs. Use original report metadata to verify
-- simultaneous source and clock. Never restore an absent measurement.
SET threads=10;
SET VARIABLE dev=(SELECT list('@DEV@/'||column0||'/inputs.parquet' ORDER BY column0)
 FROM read_csv('land',header=false,delim=' ',all_varchar=true));
CREATE TEMP TABLE channels AS
 SELECT split_part(filename,'/',-2) station,element,greatest(a,341888) AS first_hour,
 list_slice(vals,greatest(1,341889-a),368192-a) AS visible
 FROM read_parquet(getvariable('dev'),filename=true)
 WHERE element IN ('wind_speed','wind_direction') AND a<368192 AND a+len(vals)>341888;
CREATE TEMP TABLE pairs AS
 WITH v AS (
 SELECT station,element,first_hour+generate_subscripts(visible,1)-1 AS hr,unnest(visible) AS x
 FROM channels)
 SELECT s.station,s.hr,s.x AS speed,if(s.x=0,0,d.x) AS bearing FROM v s LEFT JOIN v d ON s.station=d.station AND s.hr=d.hr AND d.element='wind_direction'
 WHERE s.element='wind_speed' AND s.x IS NOT NULL AND (s.x=0 OR d.x IS NOT NULL);
SET VARIABLE reports=(SELECT list(column0 ORDER BY column0)
 FROM read_csv('raw-files',header=false,all_varchar=true) WHERE column0 NOT LIKE '%GHCNh_USL%' AND column0 NOT LIKE '%USW00000412%');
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
SELECT (SELECT count(*) FROM pairs) visible,count(*) matched,count(distinct station) n,
 countif(speed=0) calm,countif(hr>=352056 AND hr<352080) leap_day FROM matched;
SELECT src,report,count(*) n_hours,count(distinct station) sites FROM matched GROUP BY ALL ORDER BY ALL;
SELECT if(count(*)=0,'ok',error('shared source station')) AS aliases FROM (SELECT src,alias FROM matched GROUP BY ALL HAVING count(distinct station)>1);
COPY (SELECT station,hr::INT hr,speed,bearing FROM matched ORDER BY station,hr)
 TO 'visible.parquet' (FORMAT PARQUET,COMPRESSION ZSTD);
COPY (SELECT station,count(*) n,min(hr) first_hr,max(hr) last_hr,countif(speed=0) calm,countif(hr>=352056 AND hr<352080) leap_day
 FROM matched GROUP BY station ORDER BY station) TO 'eligible.csv' (HEADER);
