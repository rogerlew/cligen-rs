.bail on
SET threads=2;
SET memory_limit='1450MB';
CREATE TEMP TABLE labels AS FROM 'challenge/key/*.parquet';
WITH d AS (SELECT sid,t//24 AS day,count(*) AS n,count(DISTINCT t) AS ticks FROM labels GROUP BY 1,2),
 dates AS (SELECT *,lead(day) OVER(PARTITION BY sid ORDER BY day) AS next_day FROM d)
SELECT if(count(*)=1774 AND count(DISTINCT sid)=124 AND countif(n<>24 OR ticks<>24 OR next_day-day<2)=0,
 'pass',error('challenge date selection')) AS challenge_dates FROM dates;
-- Check that replacing exactly the new holes with their answers recovers the pinned v1 mask.
WITH orig AS (SELECT split_part(parse_filename(filename),'.',1)::INT AS sid,count(*) AS n,
 bit_xor(hash(t,temp,qc)) AS sig FROM read_parquet('masked/*.parquet',filename=true) GROUP BY 1),
 extra AS (SELECT split_part(parse_filename(filename),'.',1)::INT AS sid,t,temp,qc
 FROM read_parquet('challenge/masked/*.parquet',filename=true)),
 restored AS (SELECT sid,count(*) AS n,bit_xor(hash(t,coalesce(truth,temp),coalesce(grade,qc))) AS sig,
 count(truth) AS k,countif(truth IS NOT NULL AND (temp IS NOT NULL OR qc<>0)) AS leaks
 FROM extra LEFT JOIN labels USING(sid,t) GROUP BY 1)
SELECT if(count(*)=534 AND sum(k)=42576 AND sum(leaks)=0,
 'pass',error('challenge projection')) AS masked FROM orig JOIN restored USING(sid,n,sig);
