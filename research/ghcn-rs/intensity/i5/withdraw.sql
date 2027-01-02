.bail on
SET threads=4;
CREATE MACRO arm(x,i) AS list_select(x,list_filter(range(1,2049),lambda j: ((j-1)//4)%2=i));
CREATE MACRO trace(x,i) AS list_slice(x,1+i*len(x)//2,(i+1)*len(x)//2);
CREATE MACRO matches_i3(a,r,i) AS (arm(a.summaries,i)=arm(r.summaries,1)
    AND trace(a.first,i)=trace(r.first,1));
SELECT IF(count(*)=31818 AND countif(a.use_joint=0 AND a.use_mask=0
  AND matches_i3(a,r,0) AND matches_i3(a,r,1))=31818,
  'pass',error('withdrawal')) AS no_atmosphere
FROM 'withdraw/draws.parquet' a JOIN 'joint/rain.parquet' r USING(key);
SELECT IF(count(*)=31818 AND countif((a.use_instability=1 OR matches_i3(a,r,0))
 AND (a.use_moisture=1 OR matches_i3(a,r,1)))=31818,'pass',error('thermo fallback')) AS thermo_fallback
FROM 'thermo/draws.parquet' a JOIN 'joint/rain.parquet' r USING(key);
SELECT IF(count(*)=31818 AND countif((a.use_mask=1 OR matches_i3(a,r,0))
 AND (a.use_joint=1 OR matches_i3(a,r,1)))=31818,'pass',error('joint fallback')) AS joint_fallback
FROM 'joint/draws.parquet' a JOIN 'joint/rain.parquet' r USING(key);
SELECT IF(count(*)=31818 AND countif((a.use_early_mask=1 OR matches_i3(a,r,0))
 AND (a.use_early=1 OR matches_i3(a,r,1)))=31818,'pass',error('early fallback')) AS early_fallback
FROM 'early/draws.parquet' a JOIN 'joint/rain.parquet' r USING(key);
SELECT IF(count(*)=31818 AND countif((a.use_terrain_mask=1 OR matches_i3(a,r,0))
 AND (a.use_terrain=1 OR matches_i3(a,r,1)))=31818,'pass',error('terrain fallback')) AS terrain_fallback
FROM 'terrain/draws.parquet' a JOIN 'joint/rain.parquet' r USING(key);
