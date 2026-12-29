.bail on
SET threads=2;
SET memory_limit='1450MB';
CREATE TEMP TABLE cases AS SELECT sid,id,a,b,b-a AS width,reserved_site,lo,stop,
 CASE WHEN fresh THEN if(a<368184,'new_station','new_joint')
 WHEN NOT reserved_site THEN 'time' ELSE if(a<368184,'repeat_station','repeat_joint') END AS fold,
 if(state='AK','AK','CONUS') AS region,lag(b) OVER(PARTITION BY sid ORDER BY a) AS prev
 FROM 'targets/*.parquet' JOIN 'stations.parquet' USING(sid);
SELECT if(count(*)=32785 AND sum(width)=1783794 AND count(DISTINCT fold)=5
 AND sum(if(width>=24,width//24,0))=65921 AND countif(a<=lo OR b>=stop
 OR prev>=a OR width NOT IN (1,2,5,12,23,24,72,168,720)
 OR (width>=24 AND a%24<>0) OR (width<24 AND a//24<>(b-1)//24)
 OR (a<368184 AND (NOT reserved_site OR b>341880)))=0,
 'pass',error('v2 calendar')) AS split FROM cases;
CREATE TEMP TABLE prior AS SELECT sid,a,b FROM 'prior/targets/*.parquet';
SELECT if((SELECT sum(b-a) FROM prior)=1552862 AND count(*)=0,
 'pass',error('reused dates')) AS disjoint FROM cases c JOIN prior p USING(sid)
 WHERE c.a//24<=(p.b-1)//24 AND p.a//24<=(c.b-1)//24;
CREATE TEMP TABLE gaps AS
 SELECT split_part(parse_filename(filename),'.',1)::INT AS sid,t
 FROM read_parquet('masked/*.parquet',filename=true) WHERE temp IS NULL AND qc=0;
WITH hidden AS (SELECT sid,unnest(range(a,b))::INT AS t FROM cases UNION ALL
 SELECT sid,unnest(range(a,b))::INT AS t FROM prior)
SELECT if(count(*)=3336656 AND count(DISTINCT (sid,t))=3336656 AND
 (SELECT count(*) FROM (SELECT sid,unnest([a-1,b]) AS t FROM cases) JOIN gaps USING(sid,t))=0,
 'pass',error('hidden hour or visible anchor')) AS geometry FROM hidden JOIN gaps USING(sid,t);
SELECT if(count(*)=118762022 AND countif((temp IS NULL)<>(qc=0) OR qc IS NULL)=0,
 'pass',error('masked values')) AS checked FROM 'masked/*.parquet';
COPY (SELECT fold,region,width,count(DISTINCT sid) AS sites,count(*) AS blocks,sum(width) AS hours
 FROM cases GROUP BY ALL ORDER BY 1,2,3) TO 'reports/support.csv' (HEADER);
COPY (SELECT fold,count(DISTINCT sid) AS sites,count(*) AS blocks,sum(width) AS hours,
 sum(if(width>=24,width//24,0)) AS days FROM cases GROUP BY fold ORDER BY fold) TO 'reports/folds.csv' (HEADER);
