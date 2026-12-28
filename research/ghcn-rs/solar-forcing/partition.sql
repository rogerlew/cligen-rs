-- @F@ is a literal assigned by the staging script. No scoring fields enter targets.
SET threads=1;
COPY (
 WITH candidates AS (
 SELECT station,lat,lon,hour,era FROM records JOIN sites USING(station) WHERE fold='@F@'
 UNION ALL SELECT station,lat,lon,hour,era FROM operational WHERE '@F@'='apply'
 )
 SELECT station,lat,lon,list(era ORDER BY hour) era FROM candidates
 GROUP BY station,lat,lon ORDER BY station
) TO 'folds/@F@/inputs/targets.parquet' (format parquet,compression zstd);
COPY (
 WITH donors AS (
 SELECT * FROM sites WHERE status='included' AND fold NOT IN ('confirm','@F@')
 )
 SELECT station,lat,lon,2019 AS year,list(era ORDER BY hour) AS era,list(truth ORDER BY hour) AS obs
 FROM records JOIN donors USING(station) GROUP BY station,lat,lon
 UNION ALL SELECT station,lat,lon,2015,era,obs FROM history JOIN donors USING(station)
 ORDER BY station,year
) TO 'folds/@F@/inputs/donors.parquet' (format parquet,compression zstd);
