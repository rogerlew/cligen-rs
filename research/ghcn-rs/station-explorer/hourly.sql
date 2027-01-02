-- The archives are physically ordered by station and hour. A constant
-- time minus row number and a dense range prove unique consecutive hours
-- without building a 325 million key hash set. Row numbers never identify sites.
CREATE TEMP TABLE hours AS
WITH native AS (
 SELECT 'GHCN' AS network,rowid AS rid,station,utc_start,local_date,fill_mask,outside_mask,review_mask FROM g.hourly
 UNION ALL
 SELECT 'SNOTEL',rowid,station,utc_start,local_date,fill_mask,outside_mask,review_mask FROM s.hourly),
 aligned AS (
 SELECT *,epoch_us(utc_start)-rid*3600000000 AS origin,
 epoch_us(utc_start)+offset_hours*3600000000 AS local_us
 FROM native LEFT JOIN q0_stations USING(network,station))
SELECT network,station,year(local_date) AS y,month(local_date) AS m,
 min(origin) lo,max(origin) hi,min(local_us) begin_us,max(local_us) end_us,
 count(*) span_hours,
 countif(utc_start IS NULL OR local_date IS NULL OR offset_hours IS NULL
 OR local_us//86400000000<>epoch_us(local_date)//86400000000
 OR (fill_mask|outside_mask|review_mask) IS NULL OR (fill_mask|outside_mask|review_mask)>63
 OR fill_mask&outside_mask<>0 OR outside_mask&9<>0
 OR (network='GHCN' AND review_mask&(fill_mask|outside_mask)<>review_mask)) AS invalid,
 countif(fill_mask&1<>0) AS t_fills,countif(fill_mask&2<>0) AS rh_fills,countif(fill_mask&4<>0) AS dew_fills,
 countif(fill_mask&8<>0) AS rain_fills,countif(fill_mask&16<>0) AS wind_fills,countif(fill_mask&32<>0) AS solar_fills,
 countif(outside_mask&2<>0) AS rh_outside,countif(outside_mask&4<>0) AS dew_outside,
 countif(outside_mask&16<>0) AS wind_outside,countif(outside_mask&32<>0) AS solar_outside,
 countif(review_mask<>0) AS reviewed
FROM aligned GROUP BY 1,2,3,4;
SELECT if(count(*)=1729 AND countif(invalid>0 OR lo<>hi OR epoch_us(first_local)<>begin_us
 OR epoch_us(last_local)<>end_us OR n<>span_hours)=0,'pass',error('Q0 hourly calendar or mask mismatch')) AS hourly_axis
FROM (SELECT network,station,min(lo) lo,max(hi) hi,min(begin_us) begin_us,max(end_us) end_us,
 sum(invalid) invalid,sum(span_hours) n FROM hours GROUP BY 1,2) FULL JOIN q0_stations USING(network,station);
SELECT if(count(*)=0,'pass',error('Q0 support counts disagree with hourly masks')) AS mask_counts
FROM (SELECT * EXCLUDE(lo,hi,begin_us,end_us,invalid) FROM hours
 EXCEPT ALL SELECT * EXCLUDE(calendar_days,complete_days,month_peak_mm) FROM q0_support);
