CREATE TEMP TABLE catalog AS FROM 'replay/catalog.json';
SELECT if(count(*)=1729 AND count(DISTINCT (network,station))=1729 AND
 (SELECT count(*) FROM (FROM q0_stations EXCEPT ALL FROM catalog))=0,
 'pass',error('catalog round trip')) AS catalog_check FROM catalog;
SELECT if(count(*)=4,'pass',error('expected signed 64 bit counts')) AS integer_counts FROM (
 SELECT * FROM (DESCRIBE FROM 'replay/monthly.parquet') UNION ALL
 SELECT * FROM (DESCRIBE FROM 'replay/observed_monthly.parquet'))
 WHERE column_name IN ('wet_days','wet_antecedents','dry_antecedents') AND column_type='BIGINT';
SELECT if(count(*)=20748 AND countif(mx1_mm_h IS NULL OR abs(mx1_mm_h-rate)>1e-10)=0,
 'pass',error('peak baseline')) AS daily_peaks
 FROM 'replay/monthly.parquet' JOIN (
 SELECT network,station,m AS month,avg(peak) AS rate FROM (
 SELECT network,station,year(local_date),month(local_date) AS m,max(max_hour_mm) AS peak
 FROM q0_daily GROUP BY network,station,year(local_date),month(local_date),day(last_day(local_date))
 HAVING count(max_hour_mm)=day(last_day(local_date))) GROUP BY 1,2,3
 ) USING(network,station,month);
