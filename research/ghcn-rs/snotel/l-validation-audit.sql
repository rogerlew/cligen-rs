.bail on
SET threads=2;
SET memory_limit='1150MB';
CREATE TEMP TABLE gaps AS SELECT sid,a,b,b-a AS width,lag(b) OVER(PARTITION BY sid ORDER BY a) AS prev,
 if(state='AK','AK','CONUS') AS region,split_part(element,':',1) AS sensor,r_first,r_stop,reserved_site,donor,
 CASE WHEN a<368184 THEN 'station' WHEN reserved_site THEN 'joint'
 WHEN donor THEN 'time' ELSE 'new_sensor' END AS fold
 FROM 'blocks/*.parquet' JOIN 'panel.parquet' USING(sid);
SELECT if(count(*)=2220 AND count(DISTINCT sid)=99 AND sum(width)=127189 AND count(DISTINCT(sensor,fold))=5
 AND countif(a<=r_first OR b>=r_stop OR (prev-1)//24>=a//24 OR width NOT IN (1,2,5,12,23,24,72,168,720)
 OR (width>=24 AND a%24<>0) OR (width<24 AND a//24<>(b-1)//24) OR a<140256 OR b>=403248
 OR (a<368184 AND (NOT reserved_site OR b>=341880 OR sensor<>'SRADV'))
 OR (donor AND (reserved_site OR sensor<>'SRADV')))=0,'pass',error('solar validation splits')) AS geometry FROM gaps;
CREATE TEMP TABLE visible AS SELECT split_part(parse_filename(filename),'.',1)::INT AS sid,t,watts,q
 FROM read_parquet('masked/*.parquet',filename=true);
CREATE TEMP TABLE targets AS SELECT sid,unnest(range(a,b))::INT AS t FROM gaps;
SELECT if((SELECT count(*) FROM targets JOIN visible USING(sid,t))=0 AND
 (SELECT count(*) FROM visible)=5135444 AND (SELECT count(DISTINCT(sid,t)) FROM targets)=127189
 AND (SELECT count(*) FROM visible JOIN 'panel.parquet' USING(sid) WHERE t<first_t OR t+1>=stop_t)=0,
 'pass',error('solar mask')) AS isolated;
COPY (SELECT sensor,fold,region,width,count(DISTINCT sid) AS sites,count(*) AS blocks,sum(width) AS hours
 FROM gaps GROUP BY ALL ORDER BY 1,2,3,4) TO 'reports/support.csv' (HEADER);
COPY (SELECT sid,a,b,width,sensor,fold,region FROM gaps ORDER BY sid,a) TO 'windows.parquet';
