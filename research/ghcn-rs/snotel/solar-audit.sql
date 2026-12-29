.bail on
SET threads=2;
SET memory_limit='1200MB';
CREATE TEMP TABLE gaps AS SELECT *,b-a AS width,lag(b) OVER(PARTITION BY sid ORDER BY a) AS prev
 FROM 'blocks/*.parquet' JOIN 'stations.parquet' USING(sid);
SELECT if(count(*)=2969 AND count(DISTINCT sid)=36 AND sum(width)=162064
 AND countif(a<=r_first OR b>=r_stop OR (prev-1)//24>=a//24
 OR width NOT IN (1,2,5,12,23,24,72,168,720) OR (width>=24 AND a%24<>0)
 OR (width<24 AND a//24<>(b-1)//24) OR a<140256 OR b>368184)=0,'pass',error('solar windows')) AS geometry FROM gaps;
CREATE TEMP TABLE visible AS SELECT split_part(parse_filename(filename),'.',1)::INT AS sid,t,watts,q FROM
 read_parquet('masked/*.parquet',filename=true);
CREATE TEMP TABLE targets AS SELECT sid,unnest(range(a,b))::INT AS t FROM gaps;
SELECT if((SELECT count(*) FROM targets JOIN visible USING(sid,t))=0 AND
 (SELECT count(*) FROM visible)=2867742 AND (SELECT count(DISTINCT(sid,t)) FROM targets)=162064,
 'pass',error('solar mask')) AS isolated;
COPY (SELECT if(state='AK','AK','CONUS') AS region,width,count(*) AS blocks,count(DISTINCT sid) AS sites,
 sum(width) AS hours FROM gaps GROUP BY ALL ORDER BY 1,2) TO 'reports/support.csv' (HEADER);
