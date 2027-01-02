.bail on
SET threads=2;
SET memory_limit='1250MB';
CREATE TEMP TABLE gaps AS SELECT sid,a,b,b-a AS width,first_t,stop_t,reserved_site,
 CASE WHEN reserved_site THEN if(a<368184,'station','joint')
 WHEN donor THEN 'time' ELSE 'new_sensor' END AS fold,if(state='AK','AK','CONUS') AS region,lag(b) OVER(PARTITION BY sid ORDER BY a) AS prev
 FROM 'blocks/*.parquet' JOIN 'panel.parquet' USING(sid);
SELECT if(count(*)=2083 AND count(DISTINCT sid)=68 AND sum(width)=97123 AND countif(
 a<=first_t OR b>=stop_t OR prev>=a OR width NOT IN (1,2,5,12,23,24,72,168,720)
 OR (width>=24 AND a%24<>0) OR (width<24 AND a//24<>(b-1)//24)
 OR (a<368184 AND (NOT reserved_site OR b>341880)))=0,
 'pass',error('moisture split')) AS split FROM gaps;
CREATE TEMP TABLE targets AS SELECT sid,fold,region,width,unnest(range(a,b))::INT AS t FROM gaps;
CREATE TEMP TABLE visible AS SELECT split_part(parse_filename(filename),'.',1)::INT AS sid,t,rh
 FROM read_parquet('masked/*.parquet',filename=true);
SELECT if((SELECT count(*) FROM targets JOIN visible USING(sid,t))=0 AND
 (SELECT count(*) FROM (SELECT sid,unnest([a-1,b]) AS t FROM gaps) JOIN visible USING(sid,t) WHERE rh IS NOT NULL)=4166,
 'pass',error('hidden moisture or anchors')) AS masked;
WITH hourly AS (SELECT split_part(parse_filename(filename),'.',1)::INT AS sid,t
 FROM read_parquet('joint/masked/*.parquet',filename=true) WHERE temp IS NULL AND qc=0)
 SELECT if(count(*)=97123 AND count(DISTINCT (sid,t))=97123,'pass',error('joint leakage')) AS joint
 FROM targets JOIN hourly USING(sid,t);
CREATE TEMP TABLE pred AS SELECT 'air' AS scenario,* FROM 'observed-output/forecasts/*.parquet'
 UNION ALL SELECT 'outage' AS scenario,* FROM 'joint-output/forecasts/*.parquet';
SELECT if(count(*)=194246 AND count(DISTINCT (scenario,sid,t))=194246
 AND countif(method<>if(scenario='air',0,1) OR review IS NULL OR donors NOT BETWEEN 0 AND 8
 OR r0+r1+r2+r3+r4+r5+r6+temp IS NULL OR NOT isfinite(r0+r1+r2+r3+r4+r5+r6+temp)
 OR (donors=0 AND r2<>r6))=0,'pass',error('prediction coverage')) AS coverage
 FROM pred JOIN targets USING(sid,t,width);
SELECT if(count(*)=97123 AND countif(a.r0<>b.r0 OR a.donors<>b.donors)=0,
 'pass',error('unpaired conditions')) AS paired FROM pred a JOIN pred b USING(sid,t)
 WHERE a.scenario='air' AND b.scenario='outage';
COPY (SELECT fold,region,width,count(DISTINCT sid) AS sites,count(*) AS blocks,sum(width) AS hours
 FROM gaps GROUP BY ALL ORDER BY 1,2,3) TO 'reports/support.csv' (HEADER);
COPY (SELECT fold,count(DISTINCT sid) AS sites,count(*) AS hours,countif(donors>0) AS with_peers,
 countif(review) AS air_review FROM targets JOIN pred USING(sid,t,width) WHERE scenario='air'
 GROUP BY fold ORDER BY fold) TO 'reports/folds.csv' (HEADER);
