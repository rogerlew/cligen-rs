.bail on
SET threads=2;
SET memory_limit='1450MB';
COPY (
 SELECT 'samples' AS relation,count(*) AS n,sum(hash(s)) AS signature FROM samples s
 UNION ALL SELECT 'alternate_rhumv',count(*),sum(hash(a)) FROM alternate_rhumv a
 UNION ALL SELECT 'metadata',count(*),sum(hash(m)) FROM metadata m
 UNION ALL SELECT 'stations',count(*),sum(hash(t)) FROM stations t
 UNION ALL SELECT 'routes',count(*),sum(hash(r)) FROM routes r
 UNION ALL SELECT 'flag_bits',count(*),sum(hash(f)) FROM flag_bits f
 ORDER BY relation
) TO '/dev/stdout' (FORMAT CSV,HEADER);
