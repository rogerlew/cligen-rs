.bail on
SET threads=8;
SET memory_limit='8GB';
CREATE TEMP TABLE b AS SELECT t.*,if(s.state='AK','AK','CONUS') AS region
 FROM targets t JOIN stations s USING(id) WHERE fold<>'development';
CREATE TEMP TABLE p AS FROM 'pred/*.parquet';
CREATE TEMP MACRO bad(x) AS (x IS NULL OR NOT isfinite(x) OR x<0);
SELECT if(count(*)=2618856 AND count(DISTINCT (block,t))=count(*) AND countif(
 id IS NULL OR t IS NULL OR t<core_start OR t>=core_end OR bad(p7) OR bad(p8)
 OR donors IS NULL OR timed IS NULL OR donors NOT BETWEEN 0 AND 8 OR timed NOT BETWEEN 0 AND donors
 OR fallback IS NULL OR bounded IS NULL OR (region='AK' AND NOT fallback)
 OR (region='CONUS' AND fallback AND (NOT bounded OR kind<>'outage'))
 OR (fallback AND (p7<>p8 OR g7 IS DISTINCT FROM g8))
 OR CASE WHEN t>=gauge_start AND t<gauge_end THEN bad(g7) OR bad(g8)
 ELSE g7 IS NOT NULL OR g8 IS NOT NULL END)=0,'pass',error('paired coverage or fallback')) AS predictions
 FROM p LEFT JOIN b USING(block);
CREATE TEMP TABLE d AS SELECT block,t//24*24 AS t,sum(p7) AS p7,sum(p8) AS p8,
 bool_and(fallback) AS fallback,bool_and(bounded) AS bounded,min(donors) AS donors
 FROM p GROUP BY 1,2;
SELECT if(count(*)=109119 AND count(daily_mm)=55899 AND countif(
 (daily_mm IS NULL)<>(kind='outage') OR greatest(abs(p7-daily_mm),abs(p8-daily_mm))>1e-7)=0,
 'pass',error('daily controls')) AS conservation FROM d JOIN b USING(block)
 JOIN daily c ON c.id=b.id AND c.t=d.t;
COPY (SELECT fold,region,kind='outage' AS outage,fallback,bounded,count(DISTINCT id) AS sites,
 count(DISTINCT block) AS blocks,count(*) AS days,countif(donors=0) AS without_peer
 FROM d JOIN b USING(block) GROUP BY ALL ORDER BY 1,2,3,4,5) TO 'reports/support.csv' (HEADER);
