.bail on
SET threads=8;
SET memory_limit='8GB';
ATTACH 'v2.duckdb' AS prior (READ_ONLY);
SELECT if(count(*)=111898266 AND countif(x.sid IS DISTINCT FROM y.sid OR (x.sid<>155 AND hash(x)<>hash(y)))=0,
 'pass',error('hourly drift')) AS other_stations FROM hourly x POSITIONAL JOIN prior.hourly y;
SELECT if(count(*)=0,'pass',error('other fields')) AS porter_nonrain FROM (
 SELECT * EXCLUDE(precip_mm,obs_precip_mm,rain_grade,rain_method,rain_flags,fill_mask,review_mask),
 fill_mask&247,review_mask&247 FROM hourly WHERE sid=155
 EXCEPT ALL
 SELECT * EXCLUDE(precip_mm,obs_precip_mm,rain_grade,rain_method,rain_flags,fill_mask,review_mask),
 fill_mask&247,review_mask&247 FROM prior.hourly WHERE sid=155);
SELECT if(count(*)=0,'pass',error('metadata drift')) AS parameters FROM (
 SELECT * EXCLUDE(rain_model) FROM stations EXCEPT ALL SELECT * EXCLUDE(rain_model) FROM prior.stations);
SELECT if(count(*)=7824 AND countif(x.mx30_mm_h IS DISTINCT FROM x.mx1_mm_h*s.mx30_factor OR
 (x.station<>'2170:NV:SNTL' AND hash(x)<>hash(y)))=0,'pass',error('monthly parameters')) AS climate
 FROM monthly x JOIN prior.monthly y USING(station,month) JOIN stations s USING(station);
SELECT if(count(*)=0,'pass',error('observed parameters')) AS observed FROM
 (FROM observed_monthly WHERE station<>'2170:NV:SNTL' EXCEPT ALL FROM prior.observed_monthly);
SELECT if((SELECT count(*) FROM i7_factors)=139 AND (SELECT count(*) FROM i7_monthly)=785
 AND (SELECT count(*) FROM (FROM i7_factors EXCEPT ALL FROM prior.i7_factors))=0
 AND (SELECT count(*) FROM (FROM i7_monthly EXCEPT ALL FROM prior.i7_monthly))=0,
 'pass',error('I7 drift')) AS i7;
SELECT if(count(*)=0,'pass',error('external dependency')) AS standalone FROM duckdb_views()
 WHERE NOT internal AND sql ILIKE '%parquet%';
