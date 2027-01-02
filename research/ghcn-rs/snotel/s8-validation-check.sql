.bail on
SET threads=2;
SET memory_limit='1450MB';
CREATE TEMP TABLE requested AS SELECT sid,unnest(range(a,b))::INT AS t FROM 'targets/*.parquet';
CREATE TEMP TABLE forecasts AS SELECT *,t//24 AS day FROM requested
 LEFT JOIN 'pred/*.parquet' USING(sid,t) LEFT JOIN 's8/*.parquet' USING(sid,t);
SELECT if(count(*)=1783794 AND count(DISTINCT (sid,t))=1783794
 AND countif(s2+s3+s4+s6+s7+s8+outage+route IS NULL OR NOT isfinite(s2+s3+s4+s6+s7+s8+outage)
 OR s8 NOT BETWEEN -65 AND 60 OR s7 NOT BETWEEN -65 AND 60 OR route NOT BETWEEN 0 AND 5
 OR abs(s8-s7)>10 OR (state='AK' AND s2<>s3)
 OR (route<4 AND s8<>s7))=0,'pass',error('forecast coverage')) AS forecast
 FROM forecasts JOIN 'stations.parquet' USING(sid);
WITH bounds AS (SELECT split_part(parse_filename(filename),'.',1)::INT AS sid,
 day,coalesce(low<=high AND ql>=2 AND qh>=2,false) AS reliable,
 coalesce(low<=high AND (ql=1 OR qh=1),false) AS estimated
 FROM read_parquet('controls/*.parquet',filename=true))
SELECT if(count(*)=1783794 AND countif((estimated<>(route>0)) OR
 (NOT reliable AND (s7<>outage OR s6<>greatest(-65,least(s3,60)))))=0,
 'pass',error('control eligibility')) AS controls FROM forecasts JOIN bounds USING(sid,day);
SELECT if(count(*)=0,'pass',error('overwritten observation')) AS preserved
 FROM 's8/*.parquet' ANTI JOIN (SELECT split_part(parse_filename(filename),'.',1)::INT AS sid,t
 FROM read_parquet('masked/*.parquet',filename=true) WHERE temp IS NULL) gaps USING(sid,t);
