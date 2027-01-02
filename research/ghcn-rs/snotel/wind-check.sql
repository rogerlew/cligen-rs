.bail on
SET threads=2;
SET memory_limit='1250MB';
CREATE TEMP TABLE expected AS SELECT sid,unnest(range(a,b))::INT AS t,b-a AS width FROM 'blocks/*.parquet';
CREATE TEMP TABLE p AS FROM 'pred/*.parquet';
SELECT if(count(*)=343237 AND count(DISTINCT (sid,t))=343237 AND (SELECT count(*) FROM p)=343237
 AND countif(donors NOT BETWEEN 0 AND 8 OR donors IS NULL OR
 s0+d0+s1+d1+s2+d2+s3+d3+s4+d4 IS NULL OR NOT isfinite(s0+d0+s1+d1+s2+d2+s3+d3+s4+d4) OR
 (s_first IS NOT NULL AND donors=0 AND (s0<>s4 OR d0<>d4)))=0,'pass',error('forecast coverage')) AS checked
 FROM p JOIN expected USING(sid,t,width) JOIN 'stations.parquet' USING(sid);
COPY (SELECT s_first IS NULL AS direction_only,count(*) AS hours,count(DISTINCT sid) AS sites,
 countif(donors>0) AS with_peers FROM p JOIN 'stations.parquet' USING(sid) GROUP BY 1 ORDER BY 1)
 TO 'reports/coverage.csv' (HEADER);
