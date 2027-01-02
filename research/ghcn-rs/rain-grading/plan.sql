CREATE TABLE sites AS FROM 'sites.csv';
SELECT cohort,count(*),sum(hi-lo),sum(complete_days),sum(accepted),min(accepted),countif(complete_days=0) FROM sites GROUP BY ALL;
COPY (WITH spans AS (SELECT *,lo+1 AS a,hi AS b FROM sites), requests AS (
SELECT DISTINCT y,x,'year_'||yr AS chunk FROM spans CROSS JOIN range(1996,2022) t(yr)
WHERE a<date_diff('hour',timestamp '1980-01-01',make_date(yr+1,1,1)) AND b>=date_diff('hour',timestamp '1980-01-01',make_date(yr,1,1))
UNION ALL SELECT DISTINCT y,x,'chunk_'||i FROM spans CROSS JOIN range(904,975) t(i)
WHERE a+87648<(i+1)*504 AND b+87648>=i*504 AND b>=368184)
SELECT chunk,y,x FROM requests ORDER BY chunk,y,x)
TO 'era/request' (DELIMITER ' ',HEADER false);
