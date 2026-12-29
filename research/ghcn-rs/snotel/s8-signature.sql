.bail on
SET threads=2;
SET memory_limit='1450MB';
-- Order-independent logical signatures. Include every stored column.
COPY (
 SELECT 'metadata' AS relation,count(*) AS n,sum(hash(m)) AS signature FROM metadata m
 UNION ALL SELECT 'methods',count(*),sum(hash(m)) FROM methods m
 UNION ALL SELECT 'decisions',count(*),sum(hash(d)) FROM decisions d
 UNION ALL SELECT 'stations',count(*),sum(hash(s)) FROM stations s
 UNION ALL SELECT 'samples',count(*),sum(hash(s)) FROM samples s
 UNION ALL SELECT 'daily',count(*),sum(hash(d)) FROM daily d
 ORDER BY relation
) TO '/dev/stdout' (FORMAT CSV,HEADER);
