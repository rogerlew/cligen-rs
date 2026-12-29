.bail on
-- Supplemental QC after scoring. Validation stage, visible RH only.
SET threads=2;
SET memory_limit='1250MB';
CREATE TEMP TABLE visible AS SELECT split_part(parse_filename(filename),'.',1)::INT AS sid,t,rh
 FROM read_parquet('masked/*.parquet',filename=true) WHERE qr=3 AND rh IS NOT NULL;
SELECT if(count(*)=0,'pass',error('held row')) AS isolation FROM visible JOIN
 (SELECT sid,unnest(range(a,b)) AS t FROM 'blocks/*.parquet') USING(sid,t);
COPY (WITH labels AS (SELECT sid,t,rh,if(t<368184,'through_2021','2022_2025') AS period FROM visible),
 runs AS (SELECT sid,period,count(*) AS n FROM
 (SELECT *,t-row_number() OVER (PARTITION BY sid,period ORDER BY t) AS g FROM labels WHERE rh=0)
 GROUP BY sid,period,g),
 stats AS (SELECT period,count(*) AS hours,count(DISTINCT sid) AS sites,countif(rh=0) AS zeros
 FROM labels GROUP BY period)
 SELECT period,hours,sites,zeros,count(DISTINCT sid) AS zero_sites,
 sum(if(n>=24,n,0)) AS long_hours,max(n) AS longest,count(DISTINCT sid) FILTER (n>=24) AS long_sites
 FROM stats JOIN runs USING(period) GROUP BY ALL ORDER BY 1) TO 'reports/visible.csv' (HEADER);
