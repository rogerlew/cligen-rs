.bail on
SET threads=1;
SET memory_limit='1100MB';
-- Stage only the already masked predictors. Keep the physical readings identical.
CREATE TEMP TABLE visible AS SELECT split_part(parse_filename(filename),'.',1)::INT AS sid,t+1 AS t,watts,q
 FROM read_parquet('../masked/*.parquet',filename=true);
CREATE TEMP TABLE gaps AS SELECT sid,a+1 AS a,b+1 AS b FROM '../blocks/*.parquet';
SELECT if(count(*)=2969 AND countif(a<first_t OR b>stop_t)=0,
 'pass',error('shifted holdouts')) AS supported FROM gaps JOIN 'stations.parquet' USING(sid);
SELECT if(count(*)=2867742 AND countif(t>=stop_t)=19 AND countif(t<first_t)=0,
 'pass',error('shifted observations')) AS clipped FROM visible JOIN 'stations.parquet' USING(sid);
SELECT if(count(*)=0,'pass',error('shifted mask')) AS isolated
 FROM (SELECT sid,unnest(range(a,b)) AS t FROM gaps) JOIN visible USING(sid,t);
COPY (SELECT sid,t,watts,q FROM visible JOIN 'stations.parquet' USING(sid)
 WHERE t<stop_t ORDER BY sid,t) TO 'visible' (FORMAT PARQUET,PARTITION_BY(sid),WRITE_PARTITION_COLUMNS true);
COPY (FROM gaps ORDER BY sid,a) TO 'targets' (FORMAT PARQUET,PARTITION_BY(sid),WRITE_PARTITION_COLUMNS true);
