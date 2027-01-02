.bail on
SET threads=3;
SET memory_limit='1500MB';
WITH ranked AS (SELECT id,lat,lon,d,file_row_number+1 AS pos
 FROM read_parquet('prism/thermal.parquet',file_row_number=true)),
ordered AS (SELECT *,row_number() OVER(ORDER BY id) AS site FROM 'stations.parquet' WHERE state<>'AK')
SELECT if(count(*)=508*9498 AND countif(pos<>(site-1)*9498+1+(d-DATE '1996-01-01'))=0,
 'pass',error('PRISM dates')) AS calendar FROM ranked JOIN ordered USING(id,lat,lon);
CREATE TEMP TABLE missing AS
 WITH series AS (SELECT split_part(parse_filename(filename),'.',1)::INT AS sid,t,temp
 FROM read_parquet('masked/*.parquet',filename=true))
 SELECT sid,t FROM series WHERE temp IS NULL;
SELECT if(count(*)=3951891,'pass',error('missing hours')) AS inputs FROM missing;
CREATE TEMP TABLE p AS FROM 'pred/*.parquet';
SELECT if(count(*)=3951288 AND count(DISTINCT (sid,t))=count(*)
 AND countif(NOT isfinite(s0+s1+s2+s3+s4+s5+s6+s7) OR s0+s1+s2+s3+s4+s5+s6+s7 IS NULL)=0
 AND (SELECT count(*) FROM p ANTI JOIN missing USING(sid,t))=0,
 'pass',error('prediction coverage')) AS forecasts FROM p;
