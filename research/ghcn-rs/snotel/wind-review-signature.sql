.bail on
SET threads=2;
SET memory_limit='1200MB';
COPY (
 SELECT 'wind_review' AS relation,count(*) AS n,sum(hash(w)) AS signature FROM wind_review w
 UNION ALL SELECT 'wind_review_reasons',count(*),sum(hash(r)) FROM wind_review_reasons r
 UNION ALL SELECT 'reviewed_hours',count(*),sum(hash(sid,t,review_flags,review_max_ms)) FROM reviewed_hours
 ORDER BY 1) TO '/dev/stdout' (FORMAT CSV,HEADER);
