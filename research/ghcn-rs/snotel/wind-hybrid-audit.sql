.bail on
SET threads=2;
SET memory_limit='1250MB';
CREATE TEMP TABLE gaps AS SELECT sid,cohort,a,b,b-a AS width,s_first,s_stop,d_first,d_stop,
 if(state='AK','AK','CONUS') AS region,lag(b) OVER(PARTITION BY sid ORDER BY a) AS prev
 FROM 'blocks/*.parquet' JOIN 'stations.parquet' USING(sid);
SELECT if(count(*)=3703 AND count(DISTINCT sid)=71 AND count(DISTINCT (sid,cohort))=71
 AND sum(width)=185212 AND sum(if(cohort='check',width,0))=69405
 AND countif(a<=greatest(s_first,d_first) OR b>=least(s_stop,d_stop) OR b>341880 OR a<140256
 OR width NOT IN (1,2,5,12,23,24,72,168,720) OR prev>=a OR (width>=24 AND a%24<>0)
 OR (width<24 AND a//24<>(b-1)//24) OR cohort NOT IN ('select','check'))=0,
 'pass',error('calendar or cohort')) AS geometry FROM gaps;
SELECT if(count(*)=0,'pass',error('previous test day')) AS disjoint FROM gaps g
 JOIN 'prior/blocks/*.parquet' p USING(sid) WHERE g.a//24<=(p.b-1)//24 AND p.a//24<=(g.b-1)//24;
CREATE TEMP TABLE visible AS SELECT split_part(parse_filename(filename),'.',1)::INT AS sid,t,speed,bearing
 FROM read_parquet('masked/*.parquet',filename=true);
CREATE TEMP TABLE targets AS SELECT sid,cohort,region,a,b,width,unnest(range(a,b))::INT AS t FROM gaps;
WITH hidden AS (SELECT sid,t FROM targets UNION ALL SELECT sid,unnest(range(a,b))::INT AS t FROM 'prior/blocks/*.parquet')
SELECT if(count(*)=0 AND (SELECT count(*) FROM (SELECT sid,unnest([a-1,b]) AS t FROM gaps)
 JOIN visible USING(sid,t) WHERE speed IS NOT NULL AND bearing IS NOT NULL)=7406
 AND (SELECT count(*)=6635533 AND count(speed)=6308070 FROM visible)
 AND (SELECT count(DISTINCT (sid,t)) FROM targets)=185212,'pass',error('mask or endpoint')) AS masks
 FROM hidden JOIN visible USING(sid,t);
CREATE TEMP TABLE vectors AS SELECT sid,t,row_number() OVER(PARTITION BY sid ORDER BY t) AS idx
 FROM visible WHERE speed=0 OR (speed>0 AND bearing IS NOT NULL);
CREATE TEMP TABLE p AS FROM 'pred/*.parquet';
-- The visible left endpoint is exactly one rank beyond the most recent fit reading.
WITH dates AS (SELECT g.sid,a,hours,min(oldest) AS first_used,max(oldest) AS last_used,count(oldest) AS n,
 count(*) AS total FROM p JOIN targets g USING(sid,t,width) GROUP BY 1,2,3)
SELECT if(count(*)=3703*8 AND countif((hours=0 AND n<>0) OR (hours>0 AND
 (n<>total OR first_used<>last_used OR r.idx IS NULL OR l.idx-r.idx<>hours)))=0,
 'pass',error('history support')) AS histories FROM dates d JOIN vectors l ON l.sid=d.sid AND l.t=d.a-1
 LEFT JOIN vectors r ON r.sid=d.sid AND r.t=d.first_used;
SELECT if(count(*)=185212*8 AND (SELECT count(*) FROM p)=185212*8 AND count(DISTINCT(sid,t,hours))=185212*8
 AND countif(hours NOT IN (0,6,24,72,168,720,2160,8760) OR donors NOT BETWEEN 0 AND 8 OR donors IS NULL
 OR s2+d2+s4+d4+s5+d5+s6+d6+s7+d7 IS NULL OR NOT isfinite(s2+d2+s4+d4+s5+d5+s6+d6+s7+d7)
 OR s5<>if(width<=24,s2,s4) OR d5<>if(width<=24,d2,d4)
 OR s6<>if(least(t-a+1,b-t)<=12,s2,s4) OR d6<>if(least(t-a+1,b-t)<=12,d2,d4)
 OR (hours=0 AND least(t-a+1,b-t)>12 AND (s7<>s4 OR d7<>d4)))=0,
 'pass',error('hybrid or support')) AS forecasts FROM p JOIN targets USING(sid,t,width);
SELECT if(count(*)=185212 AND countif(n<>1)=0,'pass',error('N4 depends on history')) AS peers
 FROM (SELECT sid,t,count(DISTINCT(s4,d4,donors)) AS n FROM p GROUP BY 1,2);
COPY (SELECT cohort,region,width,count(DISTINCT sid) AS sites,count(DISTINCT(sid,a)) AS blocks,
 count(*) AS hours,countif(donors>0) AS with_peers FROM targets JOIN p USING(sid,t,width)
 WHERE hours=0 GROUP BY ALL ORDER BY 1,2,3) TO 'reports/support.csv' (HEADER);
COPY (SELECT cohort,hours AS budget,count(*) AS blocks,median(a-oldest-1) AS median_span,
 max(a-oldest-1) AS longest_span FROM p JOIN targets USING(sid,t,width)
 WHERE a=t GROUP BY ALL ORDER BY 1,2) TO 'reports/history.csv' (HEADER);
