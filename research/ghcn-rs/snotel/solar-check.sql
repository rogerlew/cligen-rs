.bail on
SET threads=2;
SET memory_limit='1250MB';
WITH audit AS (SELECT sid,count(*) AS n,countif(t<>first_t+f.file_row_number OR t IS NULL OR
 split_part(parse_filename(f.filename),'.',1)::INT<>sid OR light IS NULL OR peers NOT BETWEEN 0 AND 8 OR
 light<l0 OR (light=0 AND (l4<>0 OR l5<>0)) OR (peers=0 AND l4<>l0)) AS wrong FROM
 read_parquet('external/*.parquet',filename=true,file_row_number=true) f JOIN 'stations.parquet' USING(sid) GROUP BY sid)
 SELECT if(count(*)=36 AND sum(n)=5085950 AND countif(wrong<>0 OR n<>stop_t-first_t)=0,
 'pass',error('external support')) AS air_windows FROM audit JOIN 'stations.parquet' USING(sid);
WITH targets AS (SELECT sid,unnest(range(a,b))::INT AS t,b-a AS width FROM 'blocks/*.parquet'),
 joined AS (SELECT p.*,l0,l4,l5,light FROM 'pred/*.parquet' p JOIN targets USING(sid,t,width)
 JOIN 'external/*.parquet' USING(sid,t))
 SELECT if(count(*)=162064 AND count(DISTINCT(sid,t))=162064 AND
 (SELECT count(*) FROM 'pred/*.parquet')=162064 AND
 countif(list_count([l0,l1,l2,l3,l4,l5])<>6 OR least(l0,l1,l2,l3,l4,l5)<0
 OR greatest(l0,l1,l2,l3,l4,l5)>1500 OR (light=0 AND greatest(l0,l1,l2,l3,l4,l5)>0))=0,
 'pass',error('incomplete solar forecasts')) AS coverage FROM joined;
