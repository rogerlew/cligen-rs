.bail on
SET threads=2;
SET memory_limit='1450MB';
CREATE TEMP TABLE gaps AS SELECT *,b-a AS width,lag(b) OVER(PARTITION BY sid ORDER BY a) AS prev
 FROM 'blocks/*.parquet' JOIN 'stations.parquet' USING(sid);
SELECT if(count(*)=3790 AND sum(width)=202931 AND count(DISTINCT sid)=47
 AND countif(a<=rh_first OR b>=rh_stop OR prev>=a OR width NOT IN (1,2,5,12,23,24,72,168,720)
 OR (width>=24 AND a%24<>0) OR (width<24 AND a//24<>(b-1)//24) OR b>368184)=0,
 'pass',error('moisture holdouts')) AS geometry FROM gaps;
CREATE TEMP TABLE masked AS SELECT split_part(parse_filename(filename),'.',1)::INT AS sid,t,rh,dew,qr,qd,source
 FROM read_parquet('masked/*.parquet',filename=true);
CREATE TEMP TABLE targets AS SELECT sid,unnest(range(a,b))::INT AS t FROM gaps;
SELECT if((SELECT count(*) FROM targets JOIN masked USING(sid,t))=0 AND
 (SELECT count(*) FROM (SELECT sid,unnest([a-1,b]) AS t FROM gaps)
 JOIN masked USING(sid,t) WHERE rh IS NOT NULL)=7580 AND
 (SELECT count(rh) FROM masked)=4302057-202931 AND (SELECT count(DISTINCT (sid,t)) FROM targets)=202931,
 'pass',error('joint mask leakage or anchor')) AS masked_support;
COPY (SELECT if(state='AK','AK','CONUS') AS region,width,count(DISTINCT sid) AS sites,
 count(*) AS blocks,sum(width) AS hours FROM gaps GROUP BY 1,2 ORDER BY 1,2) TO 'reports/support.csv' (HEADER);
COPY (WITH z AS (SELECT sid,t-row_number() OVER(PARTITION BY sid ORDER BY t) AS grp FROM 'source/*/*.parquet' WHERE rh=0),
 runs AS (SELECT sid,grp,count(*) AS n FROM z GROUP BY 1,2)
SELECT count(*) AS runs,count(DISTINCT sid) AS sites,sum(n) AS hours,sum(n) FILTER(n>=24) AS long_hours,
 max(n) AS longest FROM runs) TO 'reports/zeros.csv' (HEADER);
