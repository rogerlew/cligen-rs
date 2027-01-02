.bail on
SET threads=2;
SET memory_limit='1450MB';
-- Order-independent logical signatures. Include every stored column.
COPY (
 SELECT 'metadata' AS relation,count(*) AS n,sum(hash(m)) AS signature FROM metadata m
 UNION ALL SELECT 'methods',count(*),sum(hash(m)) FROM methods m
 UNION ALL SELECT 'stations',count(*),sum(hash(s)) FROM stations s
 UNION ALL SELECT 'samples',count(*),sum(hash(s)) FROM samples s
 UNION ALL SELECT 'spatial_support',count(*),sum(hash(d)) FROM spatial_support d
 UNION ALL SELECT 'review_reasons',count(*),sum(hash(r)) FROM review_reasons r
 ORDER BY relation
) TO '/dev/stdout' (FORMAT CSV,HEADER);
