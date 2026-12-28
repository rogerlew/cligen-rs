-- Label 0 ends at 12Z on January 1. Remove all PRISM fields together.
CREATE MACRO drop_day(i) AS (i%32 IN (3,4,13,14,15,16,17,18,19,26));
CREATE TEMP TABLE masked AS
SELECT station,idx,IF(drop_day(idx),NULL,tmin) AS tmin,IF(drop_day(idx),NULL,tmax) AS tmax,
 IF(drop_day(idx),NULL,td) AS td FROM valid;
COPY (SELECT station,idx,tmin,tmax FROM masked ORDER BY station,idx) TO 'base/extrema.parquet' (format parquet,compression zstd);
COPY (SELECT station,list(td ORDER BY idx) AS td FROM masked GROUP BY station ORDER BY station)
 TO 'base/moisture.parquet' (format parquet,compression zstd);
