.bail on
SET threads=1;
-- Seven artificial records on one existing ERA5 cell. Cross midnight on leap day.
SET VARIABLE lo=date_diff('hour',TIMESTAMP '1980-01-01',TIMESTAMP '2000-02-29')::INT;
COPY (SELECT i::INT AS sid,'test-'||i AS id,45.0::DOUBLE+i/20. AS lat,-115.0::DOUBLE AS lon,
 2000::DOUBLE AS elevation_m,-8 AS utc_offset,'548_277' AS cell,getvariable('lo') AS first_t,
 first_t+48 AS stop_t,if(i<5,first_t,NULL) AS s_first,if(i<5,stop_t,NULL) AS s_stop,
 if(i<6,first_t,NULL) AS d_first,if(i<6,stop_t,NULL) AS d_stop FROM range(7) r(i) ORDER BY i)
 TO 'stations.parquet';
-- Histories 0, 6, 5, 6 with one surviving bearing, 24, direction only, neither.
COPY (WITH gaps(sid,a) AS (VALUES (0,1),(1,7),(2,6),(3,7),(4,25),(5,7)),
 flags AS (SELECT sid,j,getvariable('lo')+j::INT AS t,j>=a AND j<a+3 AS gap FROM gaps CROSS JOIN range(48) h(j))
 SELECT sid,t,if(sid<5 AND NOT gap,6::DOUBLE,NULL) AS speed,
 if(NOT gap OR (sid=3 AND j=8),360::DOUBLE,NULL) AS bearing,
 if(speed IS NULL,0,3) AS qs,if(bearing IS NULL,0,3) AS qd FROM flags
 WHERE NOT gap OR (sid=3 AND j=8) ORDER BY sid,t) TO 'source' (FORMAT PARQUET,PARTITION_BY(sid));
