.bail on
SET threads=6;
SET memory_limit='4GB';
SET max_temp_directory_size='0B';
ATTACH 'docs/work-packages/20261226-ghcn/raw/us-1980-2025.duckdb' AS gd (READ_ONLY);
ATTACH 'docs/work-packages/20261226-ghcn/raw/hourly/national/panels.duckdb' AS nh (READ_ONLY);
ATTACH 'docs/work-packages/20261230-ghcn-rain-rebuild/raw/output/climate.duckdb' AS gh (READ_ONLY);
ATTACH 'docs/work-packages/20261230-snotel-porter/raw/snotel-climate-v3.duckdb' AS sn (READ_ONLY);
CREATE TEMP TABLE files AS FROM read_csv('@files@',delim='\t');
SELECT count(*) AS records,countif(element='PRCP') AS prcp,
 min(month_start) AS first_month,max(month_start) AS last_month,
 if(count(line)=count(*) AND bool_and(length(line)=269),'pass',error('line width')) AS fixed_width
 FROM gd.monthly;
SELECT archive_sha256,metadata_sha256 FROM gd.source;
SELECT count(*) screened,count(distinct station) stations FROM nh.processed;
SELECT element,count(*) AS series,countif(eligible) AS eligible FROM nh.quality GROUP BY 1 ORDER BY 1;
SELECT cohort,count(*) AS stations FROM gh.stations GROUP BY 1 ORDER BY 1;
SELECT element,count(*) edges,count(distinct donor) donors FROM gh.links GROUP BY 1 ORDER BY 1;
SELECT if(count(*)=0,'pass',error('GHCN missing digest')) AS ghcn_digests FROM gh.sources ANTI JOIN files USING(sha256);
SELECT if(count(*)=0,'pass',error('SNOTEL missing digest')) AS awdb_digests FROM sn.sources s
 ANTI JOIN files f ON s.parquet_sha256=f.sha256 AND ends_with(f.path,'/'||s.job||'.parquet');
SELECT if(count(*)=0,'pass',error('missing predictor')) AS forcing_digests FROM sn.predictors ANTI JOIN files USING(sha256);
SELECT station,lo,first_t,stop_t,stop,first_local FROM sn.stations WHERE first_t<>lo OR stop_t<>stop;
SELECT station,action,count(*) AS days FROM sn.porter_daily GROUP BY 1,2 ORDER BY 1,2;
SELECT count(*) blocks,count(distinct(station,utc_start)) starts,
 count(distinct(station,utc_start,duration)) duration_keys FROM gh.rain_blocks;
SELECT 'ghcn' network,count(*) i7_targets FROM gh.i7_factors
 UNION ALL SELECT 'snotel',count(*) FROM sn.i7_factors ORDER BY 1;
