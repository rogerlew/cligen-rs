.bail on
SET threads=2;
SET memory_limit='1250MB';
CREATE TEMP TABLE gaps AS SELECT *,b-a AS width,lag(b) OVER(PARTITION BY sid ORDER BY a) AS prev
 FROM 'blocks/*.parquet' JOIN 'stations.parquet' USING(sid);
SELECT if(count(*)=6460 AND count(DISTINCT sid)=83 AND sum(width)=343237 AND sum(if(s_first IS NULL,0,width))=310087
 AND countif(a<=greatest(d_first,s_first) OR b>=least(d_stop,s_stop) OR prev>=a
 OR width NOT IN (1,2,5,12,23,24,72,168,720) OR (width>=24 AND a%24<>0)
 OR (width<24 AND a//24<>(b-1)//24) OR a<140256 OR b>368184)=0,'pass',error('wind holdouts')) AS geometry FROM gaps;
CREATE TEMP TABLE visible AS SELECT split_part(parse_filename(filename),'.',1)::INT AS sid,t,speed,bearing
 FROM read_parquet('masked/*.parquet',filename=true);
CREATE TEMP TABLE targets AS SELECT sid,unnest(range(a,b))::INT AS t FROM gaps;
SELECT if((SELECT count(*) FROM targets JOIN visible USING(sid,t))=0 AND
 (SELECT count(*) FROM (SELECT sid,s_first,unnest([a-1,b]) AS t FROM gaps)
 JOIN visible USING(sid,t) WHERE bearing IS NOT NULL AND (s_first IS NULL OR speed IS NOT NULL))=12920 AND
 (SELECT count(speed)=6493282 AND count(bearing)=7456823 FROM visible) AND
 (SELECT count(DISTINCT (sid,t)) FROM targets)=343237,'pass',error('wind mask or anchors')) AS isolated;
COPY (SELECT if(state='AK','AK','CONUS') AS region,s_first IS NULL AS direction_only,width,
 count(DISTINCT sid) AS sites,count(*) AS blocks,sum(width) AS hours FROM gaps GROUP BY 1,2,3 ORDER BY 1,2,3)
 TO 'reports/support.csv' (HEADER);
COPY (WITH z AS (SELECT sid,t-row_number() OVER(PARTITION BY sid ORDER BY t) AS grp FROM visible WHERE speed=0),
 runs AS (SELECT sid,grp,count(*) AS n FROM z GROUP BY 1,2)
 SELECT count(*) AS runs,count(DISTINCT sid) AS sites,sum(n) AS hours,sum(n) FILTER(n>=24) AS long_hours,
 max(n) AS longest FROM runs) TO 'reports/zeros.csv' (HEADER);
