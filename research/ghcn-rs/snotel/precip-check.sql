.bail on
SET threads=8;
SET memory_limit='12GB';
ATTACH 'development.duckdb' AS dev (READ_ONLY);
ATTACH 'preflight.duckdb' AS pre (READ_ONLY);
CREATE TEMP TABLE manifests AS FROM read_csv('validation/*.csv',header=false,columns={
 id:'VARCHAR',field:'VARCHAR',accepted:'INT',retained:'INT',scored:'INT',suppressed:'INT'});
-- Only builder-side counters cross the reserved-answer boundary.
SELECT if(count(*)=652*4 AND countif(accepted<>retained+scored+suppressed OR accepted<>n)=0,
 'pass',error('retained/scored mismatch')) AS conservation FROM manifests JOIN (SELECT id,CASE field WHEN 'rain_day' THEN 'daily' WHEN 'rain_direct' THEN 'direct' ELSE field END AS field,n FROM pre.expected) USING(id,field);
CREATE TEMP TABLE hh AS SELECT id,min(t) a,max(t)+1 b,count(*) n,min(t-rowid) AS lo_delta,max(t-rowid) AS hi_delta,
 count(temp_c) AS temp,count(gauge_mm) AS gauge,count(direct_mm) AS direct,
 countif((gauge_mm IS NULL)<>(gauge_qc IS NULL) OR (direct_mm IS NULL)<>(direct_qc IS NULL)
 OR gauge_mm<0 OR direct_mm<0) AS bad FROM hourly GROUP BY id;
CREATE TEMP TABLE dd AS SELECT id,min(t) a,max(t)+24 b,count(*) n,min(t-24*rowid) AS lo_delta,max(t-24*rowid) AS hi_delta,
 count(daily_mm) AS daily,countif((daily_mm IS NULL)<>(daily_qc IS NULL) OR daily_mm<0 OR t%24<>0) AS bad
 FROM daily GROUP BY id;
SELECT if(count(*)=652 AND sum(h.n)=111898267 AND sum(d.n)=4662394
 AND countif(h.a<>lo OR h.b<>hi OR d.a<>((lo+23)//24)*24 OR d.b<>hi//24*24 OR h.bad+d.bad>0
 OR h.hi_delta<>h.lo_delta OR d.hi_delta<>d.lo_delta OR h.n<>hi-lo OR d.n*24<>d.b-d.a)=0,
 'pass',error('missing or duplicated calendar labels')) AS coverage FROM stations JOIN hh h USING(id) JOIN dd d USING(id);
SELECT if(count(*)=2608 AND countif(retained<>CASE field WHEN 'temp' THEN temp WHEN 'daily' THEN daily
 WHEN 'gauge' THEN gauge WHEN 'direct' THEN direct END)=0,'pass',error('published inputs'))
 AS masked_counts FROM manifests JOIN hh USING(id) JOIN dd USING(id);
WITH span AS (
 SELECT *,lag(mask_end) OVER(PARTITION BY id ORDER BY mask_start) AS prev FROM targets)
SELECT if(count(*)=173167 AND count(DISTINCT block)=count(*) AND count(DISTINCT id)=652
 AND countif(mask_start<=prev OR mask_start<lo OR mask_end>=hi OR mask_start%24<>0 OR mask_end%24<>0
 OR fold<>role_for(reserved_site,year(local_start)) OR fold='excluded'
 OR year(local_stamp(mask_start))<>year(local_stamp(mask_end))
 OR era<>(mask_start>=era_lo AND mask_end<era_hi) OR b.strict_site<>s.strict_site
 OR NOT (era OR b.strict_site) OR core_start<mask_start OR core_end>mask_end OR gauge_start<mask_start
 OR gauge_end>mask_end OR gauge_start>=gauge_end OR CASE kind
 WHEN 'outage' THEN days NOT IN (3,7,30) OR mask_start<>core_start-24 OR mask_end<>core_end+24
   OR gauge_start<>mask_start OR gauge_end<>mask_end
 WHEN 'october' THEN days<>2 OR month(local_start)<>9 OR day(local_start)<>30 OR gauge_gap_h<>47
 WHEN 'short' THEN days<>1 OR gauge_gap_h NOT IN (1,2,5,6,12)
 WHEN 'midnight' THEN days<>1 OR gauge_gap_h<>23 OR gauge_start<>core_start+1
 WHEN 'direct' THEN id<>'2170:NV:SNTL' OR days<>1 OR gauge_gap_h<>23
 ELSE true END)=0,'pass',error('bounds or folds')) AS geometry FROM span b JOIN stations s USING(id);
CREATE TEMP TABLE hidden AS
 SELECT id,kind,gauge_start,gauge_end,unnest(range(mask_start,mask_end))::INT AS t FROM blocks;
SELECT if(count(*)=(SELECT sum(mask_end-mask_start) FROM blocks)
 AND countif(direct_mm IS NOT NULL OR (kind='outage' AND temp_c IS NOT NULL)
 OR (t>=gauge_start AND t<gauge_end AND gauge_mm IS NOT NULL))=0,
 'pass',error('exposed hourly target')) AS hourly_mask FROM hourly JOIN hidden USING(id,t);
SELECT if(count(*)=(SELECT sum((mask_end-mask_start)//24) FROM blocks)
 AND countif((daily_mm IS NULL)<>(kind='outage'))=0,
 'pass',error('daily control leak')) AS mass_mask FROM daily JOIN hidden USING(id,t);
WITH endpoints AS (
 SELECT id,gauge_start-1 AS t FROM blocks WHERE kind<>'outage'
 UNION ALL SELECT id,gauge_end FROM blocks WHERE kind<>'outage')
SELECT if(count(gauge_mm)=(SELECT count(*) FROM endpoints),'pass',error('missing conditional anchor')) AS anchors
 FROM endpoints JOIN hourly USING(id,t);
SELECT if(count(DISTINCT a.block)=(SELECT count(*) FROM development_blocks)
 AND countif(b.block IS NULL OR b.fold<>'development' OR a.t<core_start OR a.t>=core_end
 OR mm<0 OR NOT isfinite(mm) OR qc NOT IN ('V','C','E') OR
 CASE field WHEN 'daily' THEN kind<>'outage' OR a.t%24<>0
 WHEN 'gauge' THEN a.t<gauge_start OR a.t>=gauge_end
 WHEN 'direct' THEN id<>'2170:NV:SNTL' OR kind='short' ELSE true END)=0,
 'pass',error('bad development key')) AS answer_scope FROM dev.answers a LEFT JOIN blocks b USING(block);
WITH labels AS (SELECT block,field,count(*) AS n,count(DISTINCT t) AS k FROM dev.answers GROUP BY 1,2)
SELECT if(count(*)=(SELECT count(*) FROM development_blocks)
 AND countif(n IS NULL OR n<>k OR CASE kind WHEN 'outage' THEN n<>days
 WHEN 'direct' THEN n<>24 WHEN 'october' THEN n<24 ELSE n<>gauge_gap_h END)=0,
 'pass',error('primary target counts')) AS answer_counts
 FROM development_blocks b LEFT JOIN labels l ON b.block=l.block AND
 l.field=CASE b.kind WHEN 'outage' THEN 'daily' WHEN 'direct' THEN 'direct' ELSE 'gauge' END;
