.bail on
SET threads=3;
SET memory_limit='1500MB';
CREATE TEMP TABLE p AS FROM 'pred/*.parquet';
CREATE TEMP TABLE cases AS SELECT sid,unnest(range(a,b))::INT AS t FROM 'targets/*.parquet';
SELECT if(count(*)=1552862 AND count(DISTINCT (sid,t))=count(*)
 AND countif(s7 IS NULL OR outage IS NULL OR s4 IS NULL OR s6 IS NULL OR s2 IS NULL OR s3 IS NULL
 OR NOT isfinite(s7+outage+s4+s6+s2+s3) OR s7 NOT BETWEEN -65 AND 60 OR outage NOT BETWEEN -65 AND 60
 OR (state='AK' AND s2<>s3))=0,'pass',error('reserved coverage')) AS forecasts
 FROM cases LEFT JOIN p USING(sid,t) JOIN 'stations.parquet' USING(sid);
CREATE TEMP TABLE bounds AS SELECT split_part(parse_filename(filename),'.',1)::INT AS sid,
 day,coalesce(low<=high AND ql>=2 AND qh>=2,false) AS usable
 FROM read_parquet('controls/*.parquet',filename=true);
SELECT if(count(*)=1552862 AND countif(NOT usable AND (s7<>outage OR s6<>greatest(-65,least(s3,60))))=0,
 'pass',error('outage parity')) AS fallback FROM
 (SELECT *,t//24 AS day FROM cases JOIN p USING(sid,t)) JOIN bounds USING(sid,day);
SELECT if(count(*)=0,'pass',error('overwritten observations')) AS visible FROM p ANTI JOIN
 (SELECT split_part(parse_filename(filename),'.',1)::INT AS sid,t
 FROM read_parquet('masked/*.parquet',filename=true) WHERE temp IS NULL) o USING(sid,t);
