.bail on
SET threads=2;
SET memory_limit='1250MB';
COPY (
 SELECT 'samples' AS relation,count(*) AS n,sum(hash(s)) AS signature FROM samples s
 UNION ALL SELECT 'metadata',count(*),sum(hash(m)) FROM metadata m
 UNION ALL SELECT 'stations',count(*),sum(hash(s)) FROM stations s
 UNION ALL SELECT 'methods',count(*),sum(hash(m)) FROM methods m
 ORDER BY 1) TO '/dev/stdout' (FORMAT CSV,HEADER);
