.bail on
SET threads=2;
SET memory_limit='1250MB';
CREATE TEMP TABLE gaps AS SELECT *,b-a AS width,lag(b) OVER(PARTITION BY sid ORDER BY a) AS prev,
 CASE WHEN reserved_site THEN if(a<368184,'station','joint') WHEN donor THEN 'time' ELSE 'new_sensor' END AS fold,s_first IS NULL AS dir_only,if(state='AK','AK','CONUS') AS region
 FROM 'blocks/*.parquet' JOIN 'panel.parquet' USING(sid);
SELECT if(count(*)=3970 AND count(DISTINCT sid)=114 AND sum(width)=211347 AND sum(if(dir_only,0,width))=202069
 AND countif(a<=greatest(d_first,s_first) OR b>=least(d_stop,s_stop) OR prev>=a
 OR width NOT IN (1,2,5,12,23,24,72,168,720) OR (width>=24 AND a%24<>0)
 OR (width<24 AND a//24<>(b-1)//24) OR a<140256 OR b>403248
 OR (a<368184 AND (NOT reserved_site OR b>341880))
 OR (fold='new_sensor' AND NOT dir_only AND s_first<368184))=0,'pass',error('wind splits')) AS geometry FROM gaps;
CREATE TEMP TABLE visible AS SELECT split_part(parse_filename(filename),'.',1)::INT AS sid,t,speed,bearing
 FROM read_parquet('masked/*.parquet',filename=true);
CREATE TEMP TABLE targets AS SELECT sid,fold,dir_only,region,width,unnest(range(a,b))::INT AS t FROM gaps;
SELECT if((SELECT count(*) FROM targets JOIN visible USING(sid,t))=0 AND
 (SELECT count(*) FROM (SELECT sid,dir_only,unnest([a-1,b]) AS t FROM gaps)
 JOIN visible USING(sid,t) WHERE bearing IS NOT NULL AND (dir_only OR speed IS NOT NULL))=7940 AND
 (SELECT count(speed)=11263437 AND count(bearing)=12498835 FROM visible) AND
 (SELECT count(DISTINCT (sid,t)) FROM targets)=211347,'pass',error('wind mask or anchors')) AS isolated;
CREATE TEMP TABLE forecasts AS FROM 'pred/*.parquet';
SELECT if(count(*)=211347 AND count(DISTINCT (sid,t))=211347 AND (SELECT count(*) FROM forecasts)=211347
 AND countif(donors NOT BETWEEN 0 AND 8 OR donors IS NULL OR
 s0+d0+s1+d1+s2+d2+s4+d4 IS NULL OR NOT isfinite(s0+d0+s1+d1+s2+d2+s4+d4) OR
 (NOT dir_only AND donors=0 AND (s0<>s4 OR d0<>d4)) OR
 (fold='new_sensor' AND NOT dir_only AND (s0<>s1 OR d0<>d1)))=0,'pass',error('forecast coverage')) AS checked
 FROM forecasts JOIN targets USING(sid,t,width);
COPY (SELECT fold,region,dir_only,width,count(DISTINCT sid) AS sites,count(*) AS blocks,sum(width) AS hours
 FROM gaps GROUP BY ALL ORDER BY 1,2,3,4) TO 'reports/support.csv' (HEADER);
COPY (SELECT fold,dir_only,count(*) AS hours,count(DISTINCT sid) AS sites,countif(donors>0) AS peers
 FROM forecasts JOIN targets USING(sid,t,width) GROUP BY 1,2 ORDER BY 1,2) TO 'reports/folds.csv' (HEADER);
