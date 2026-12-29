.bail on
ATTACH 'baseline.duckdb' AS base (READ_ONLY);
CREATE TEMP TABLE sites AS SELECT station,latitude AS lat,longitude AS lon,
 'grid/'||round((latitude+90)*4)::INT||'_'||round((longitude+180)*4)::INT||'.parquet' AS fn,
 date_diff('hour',TIMESTAMP '1980-01-01',first_local)::INT-offset_hours::INT AS start_hour,
 date_diff('hour',TIMESTAMP '1980-01-01',last_local)::INT-offset_hours::INT+1 AS stop_hour FROM base.stations;
SET VARIABLE files=(SELECT list(fn ORDER BY station) FROM sites);
CREATE TEMP TABLE solar AS SELECT station,lat,lon,start_hour,stop_hour,list(shortwave_radiation ORDER BY hr) AS era
 FROM read_parquet(getvariable('files'),filename=true) JOIN sites ON fn=filename
 WHERE hr>=start_hour AND hr<stop_hour GROUP BY ALL;
SELECT if(count(*)=50 AND sum(len(era))=11512696 AND bool_and(list_count(era)=stop_hour-start_hour),
 'pass',error('grid stage')) AS grid FROM solar;
COPY (FROM solar ORDER BY station) TO 'solar/targets.parquet' (FORMAT PARQUET,COMPRESSION ZSTD);
