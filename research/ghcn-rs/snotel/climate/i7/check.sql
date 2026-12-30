.bail on
SET threads=8;
SET memory_limit='8GB';
ATTACH 'base.duckdb' AS prior (READ_ONLY);
SELECT if((SELECT schema_id FROM identity)='snotel-climate-v2' AND (SELECT schema_id FROM prior.identity)='snotel-climate-v1'
 AND count(*)=652 AND count(mx30_factor)=652 AND countif(mx30_method='I7' AND climate_class='Dsb'
 AND fullhart_factor IS NULL AND fullhart_gauges IS NULL)=139
 AND countif(mx30_method='Fullhart' AND mx30_factor=fullhart_factor)=513,'pass',error('factor source')) AS inventory FROM stations;
SELECT if(count(*)=0,'pass',error('station metadata changed')) AS metadata FROM
 (SELECT * EXCLUDE(mx30_method,mx30_factor) FROM stations EXCEPT ALL FROM prior.stations);
SELECT if(count(*)=7824 AND count(m.mx30_mm_h)=7824 AND countif(m.mx30_mm_h IS DISTINCT FROM m.mx1_mm_h*s.mx30_factor
 OR (s.mx30_method='Fullhart' AND m.mx30_mm_h IS DISTINCT FROM b.mx30_mm_h)
 OR (s.mx30_method='I7' AND b.mx30_mm_h IS NOT NULL))=0,'pass',error('monthly peak')) AS applied
 FROM monthly m JOIN prior.monthly b USING(station,month) JOIN stations s USING(station);
SELECT if(count(*)=0,'pass',error('monthly drift')) AS unchanged FROM
 (SELECT * EXCLUDE(mx30_mm_h) FROM monthly EXCEPT ALL SELECT * EXCLUDE(mx30_mm_h) FROM prior.monthly);
SELECT if(count(*)=0,'pass',error('observed changes')) AS baseline FROM
 (FROM observed_monthly EXCEPT ALL FROM prior.observed_monthly);
SELECT if(count(*)=139 AND sum(i.storms)=29262 AND sum(i.eligible)=9015 AND sum(i.wet)=7043 AND
 countif(i.factor IS DISTINCT FROM s.mx30_factor OR i.wet<1 OR i.eligible<>z.n OR i.calendar_months<>z.k OR
 NOT isfinite(i.factor) OR i.factor<1 OR abs(z.ratio-i.factor)>1e-12 OR i.factor NOT BETWEEN member_p05 AND member_p95)=0,
 'pass',error('paired estimate')) AS ratios
 FROM i7_factors i JOIN stations s USING(station) JOIN (SELECT station,sum(eligible) n,count(*) k,
 sum(eligible*median_mm_h)/sum(eligible*hourly_mm_h) AS ratio FROM i7_monthly GROUP BY station) z USING(station);
-- Any 30-minute window fits inside two neighboring hourly intervals.
WITH h AS (SELECT sid,m,t,ticks,lead(ticks) OVER(PARTITION BY sid ORDER BY t) AS following FROM 'hours.parquet'),
 limits AS (SELECT station,h.m,max(ticks) AS peak_hour,max(ticks+following) AS peak_pair
 FROM h JOIN 'selected.csv' e USING(sid,m) GROUP BY 1,2),
 bounds AS (SELECT station,m%12+1 AS month,count(*) AS n,avg(peak_hour)/100 AS control,avg(peak_pair)/50 AS cap
 FROM limits GROUP BY 1,2)
SELECT if(count(*)=785 AND countif(n<>eligible OR abs(hourly_mm_h-control)>1e-9 OR p05_mm_h+1e-9<control OR
 median_mm_h<p05_mm_h OR p95_mm_h<median_mm_h OR p95_mm_h>cap+1e-9)=0,'pass',error('adjacent-hour bound')) AS physical
 FROM i7_monthly JOIN bounds USING(station,month);
SELECT if(count(*)=111898266 AND countif(hash(x)<>hash(y))=0,'pass',error('hourly drift')) AS hourly_parity
 FROM hourly x POSITIONAL JOIN prior.hourly y;
SELECT if(count(*)=0,'pass',error('external dependency')) AS standalone FROM duckdb_views()
 WHERE NOT internal AND sql ILIKE '%parquet%';
COPY (SELECT state,count(*) AS sites,round(min(mx30_factor),6) AS low,round(median(mx30_factor),6) AS median_factor,
 round(max(mx30_factor),6) AS high,sum(wet) AS wet_months FROM stations JOIN i7_factors USING(station)
 GROUP BY state ORDER BY state) TO 'states.csv' (HEADER);
SELECT if((SELECT count(*) FROM i7_monthly)=785 AND (SELECT count(*) FROM i7_factors)=139
 AND (SELECT count(*) FROM (FROM 'parallel/months.csv' EXCEPT ALL FROM i7_monthly))=0
 AND (SELECT count(*) FROM (FROM 'parallel/factors.csv' EXCEPT ALL FROM i7_factors))=0,
 'pass',error('model receipts')) AS evidence;
